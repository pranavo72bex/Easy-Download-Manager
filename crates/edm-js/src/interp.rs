// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! The interpreter: a program's statements run in order, its expressions worked out as the
//! language says, over scopes of names, objects and their prototypes. A thrown value travels
//! back as `Err`, a `return`, `break` or `continue` as a [`Flow`].
//!
//! The parts:
//! - here: scopes and names, and the loops;
//! - `exec`: the other statements;
//! - `eval`: expressions;
//! - `props`: reading and writing properties;
//! - `ops`: the operators and the conversions that may run a program's own code;
//! - `call`: calling and constructing, functions and classes made;
//! - `bind`: destructuring, and iteration.
//!
//! A program cannot run for ever or fill the memory: each step counts against a limit of time
//! ([`Interp::deadline`]), calls are held to a depth, and whatever is large is asked for before it
//! is built ([`Interp::room`]).

mod bind;
mod call;
mod eval;
mod exec;
mod names;
mod ops;
mod props;

pub(crate) use bind::ONE_CHARACTER;
use names::{describe, names_arguments, pattern_expr, pattern_name, pattern_names, var_names};
pub use ops::{js_pow, js_rem, Hint};

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Instant;

use crate::ast::*;
use crate::lexer::{text, Text};
use crate::object::{Class, Obj, Prop, Slot};
use crate::realm::Intrinsics;
use crate::value::{Key, Value};

/// A result: the value, or what was thrown.
pub type Res<T> = Result<T, Value>;

/// How a statement ended, when not by running to its end or throwing.
#[derive(Debug)]
pub enum Flow {
    /// It ran to its end.
    Normal,
    /// `return value`
    Return(Value),
    /// `break label`
    Break(Option<Name>),
    /// `continue label`
    Continue(Option<Name>),
}

/// A scope: its names and the scope around it.
pub type Scope = Rc<RefCell<ScopeData>>;

/// A scope's names.
pub struct ScopeData {
    vars: HashMap<Name, Binding>,
    parent: Option<Scope>,
    /// The program's own scope: its `var`s and functions are the global object's properties.
    global: bool,
}

impl ScopeData {
    /// The values of its names.
    pub(crate) fn values(&self) -> impl Iterator<Item = &Value> {
        self.vars.values().map(|binding| &binding.value)
    }
}

/// A name's value, and whether it can be changed.
pub struct Binding {
    value: Value,
    mutable: bool,
}

/// A function's call, as its body sees it.
pub struct Frame {
    /// `this`, where it has been set (a derived class's constructor has none until `super()`).
    pub this: Option<Value>,
    /// The function called.
    pub function: Option<Obj>,
    /// `new.target`
    pub new_target: Value,
    /// Where `super` looks: the method's object.
    pub home: Option<Obj>,
}

/// The interpreter: the program's world and where it is in it.
pub struct Interp {
    /// The global object (`window`, `globalThis`, `this` at the top).
    pub global: Obj,
    /// The program's own scope.
    pub global_scope: Scope,
    /// The built-in prototypes and constructors.
    pub intrinsics: Intrinsics,
    /// The calls under way.
    pub frames: Vec<Frame>,
    /// When the program must stop.
    pub deadline: Option<Instant>,
    steps: u32,
    /// The bytes [`Interp::room`] has given since it last measured, and what was held then.
    given: usize,
    /// Whether each function's code names `arguments` (worked out once per function).
    uses_arguments: HashMap<*const Function, bool>,
    /// The program's text (for a function's `toString`).
    pub source: Rc<str>,
    /// The parsed program (kept alive so functions can point into it).
    pub program: Vec<Stmt>,
    /// What a promise's settling runs, in turn, once the program's own code has run.
    pub jobs: std::collections::VecDeque<(Obj, Value)>,
}

/// The deepest calls go.
const MOST_DEPTH: usize = 400;

/// The most bytes a program is given before what it still holds is measured, and the most one
/// piece takes.
pub(crate) const MOST_LARGE: usize = 512 << 20;

impl Interp {
    /// An interpreter with the language's built-in objects and nothing else.
    pub fn new() -> Interp {
        LIVE.with(|live| live.set(live.get() + 1));
        let (global, intrinsics) = crate::realm::make();
        let global_scope = Rc::new(RefCell::new(ScopeData {
            vars: HashMap::new(),
            parent: None,
            global: true,
        }));
        let mut interp = Interp {
            global,
            global_scope,
            intrinsics,
            frames: Vec::new(),
            deadline: None,
            steps: 0,
            given: 0,
            uses_arguments: HashMap::new(),
            source: "".into(),
            program: Vec::new(),
            jobs: Default::default(),
        };
        crate::realm::fill(&mut interp);
        interp
    }

    /// Runs `src` as a program; the value of its last expression statement.
    pub fn run(&mut self, src: &str) -> Res<Value> {
        let body = crate::parser::parse(src).map_err(|e| self.syntax_error(&e.to_string()))?;
        self.source = src.into();
        let strict = body.first().is_some_and(
            |s| matches!(s, Stmt::Expr(Expr::String(t)) if **t == *text("use strict")),
        );
        let _ = strict;
        self.program = body;
        self.frames.push(Frame {
            this: Some(Value::Object(self.global.clone())),
            function: None,
            new_target: Value::Undefined,
            home: None,
        });
        let scope = self.global_scope.clone();
        let program = std::mem::take(&mut self.program);
        self.hoist(&program, &scope, true)?;
        let mut last = Value::Undefined;
        let mut result = Ok(());
        for st in &program {
            if let Stmt::Expr(e) = st {
                match self.eval(e, &scope) {
                    Ok(v) => last = v,
                    Err(e) => {
                        result = Err(e);
                        break;
                    }
                }
                continue;
            }
            match self.exec(st, &scope) {
                Ok(_) => {}
                Err(e) => {
                    result = Err(e);
                    break;
                }
            }
        }
        self.program = program;
        self.frames.pop();
        result?;
        self.run_jobs()?;
        Ok(last)
    }

    /// Runs what settled promises wait for, in turn, until none waits.
    pub fn run_jobs(&mut self) -> Res<()> {
        while let Some((job, arg)) = self.jobs.pop_front() {
            self.call(&Value::Object(job), Value::Undefined, &[arg])?;
        }
        Ok(())
    }

    // ---- errors

    /// A new error of the built-in kind `proto` with `message`.
    pub fn error_of(&self, proto: &Obj, message: &str) -> Value {
        let e = Obj::new(Some(proto.clone()), Class::Error);
        e.set_hidden(Key::str("message"), Value::str(message));
        Value::Object(e)
    }

    /// A `TypeError` to throw.
    pub fn type_error(&self, message: &str) -> Value {
        self.error_of(&self.intrinsics.type_error_proto, message)
    }

    /// A `RangeError` to throw.
    pub fn range_error(&self, message: &str) -> Value {
        self.error_of(&self.intrinsics.range_error_proto, message)
    }

    /// A `ReferenceError` to throw.
    pub fn reference_error(&self, message: &str) -> Value {
        self.error_of(&self.intrinsics.reference_error_proto, message)
    }

    /// A `SyntaxError` to throw.
    pub fn syntax_error(&self, message: &str) -> Value {
        self.error_of(&self.intrinsics.syntax_error_proto, message)
    }

    /// Counts a step, and stops the program where its time is up.
    pub(crate) fn step(&mut self) -> Res<()> {
        self.steps = self.steps.wrapping_add(1);
        if self.steps.is_multiple_of(4096) {
            self.in_time()?;
            // The small things each step makes, about.
            self.room(4096, 256)?;
        }
        Ok(())
    }

    fn in_time(&self) -> Res<()> {
        match self.deadline {
            Some(deadline) if Instant::now() >= deadline => {
                Err(self.range_error("the program ran out of time"))
            }
            _ => Ok(()),
        }
    }

    /// Asks for room for `count` things of `each` bytes, before they are built: an allocation
    /// that fails stops all of EDM, not the program alone. Nothing says when a piece is let go
    /// of, so once [`MOST_LARGE`] is given, what the objects hold is measured and counted anew.
    pub fn room(&mut self, count: usize, each: usize) -> Res<()> {
        let bytes = count.saturating_mul(each);
        if bytes > MOST_LARGE - self.given {
            self.in_time()?;
            self.given = crate::object::held();
            // Half, so that a program near the limit is not measured at every turn.
            if self.given > MOST_LARGE / 2 || bytes > MOST_LARGE - self.given {
                self.given = self.given.min(MOST_LARGE);
                return Err(self.range_error("the program asked for too much memory"));
            }
        }
        self.given += bytes;
        Ok(())
    }

    /// A moment more, and memory, for a stopped program's error to be put in words, which can
    /// run code of the program's.
    pub(crate) fn room_to_say(&mut self) {
        self.given = 0;
        self.deadline = Some(Instant::now() + std::time::Duration::from_secs(1));
    }

    /// Whether there is stack for one level more.
    pub(crate) fn not_too_deep(&self) -> Res<()> {
        if crate::stack::low() {
            return Err(self.range_error("Maximum call stack size exceeded"));
        }
        Ok(())
    }

    /// Puts `more` at the end of `out`, asking for room each time `out` has to grow: many small
    /// pieces fill the memory as well as one large.
    pub fn append<T: Clone>(&mut self, out: &mut Vec<T>, more: &[T]) -> Res<()> {
        self.step()?;
        let wanted = out.len() + more.len();
        if wanted > out.capacity() {
            let grown = wanted.max(out.capacity() * 2);
            self.room(grown, size_of::<T>())?;
            out.reserve_exact(grown - out.len());
        }
        out.extend_from_slice(more);
        Ok(())
    }

    /// [`Interp::room`] for `count` values.
    pub fn room_for_values(&mut self, count: usize) -> Res<()> {
        self.room(count, size_of::<Value>())
    }

    /// Counts what a built-in function made, where nothing else holds it yet.
    fn count_made(&mut self, made: &Value) -> Res<()> {
        let (count, each) = match made {
            Value::String(s) if Rc::strong_count(s) == 1 => (s.len(), size_of::<u16>()),
            Value::Object(o) if Rc::strong_count(&o.0) == 1 => match &o.borrow().class {
                Class::Array(items) => (items.len(), size_of::<Value>()),
                _ => return Ok(()),
            },
            _ => return Ok(()),
        };
        self.room(count, each)
    }

    // ---- scopes

    /// A scope inside `parent`.
    pub fn scope_in(parent: &Scope) -> Scope {
        Rc::new(RefCell::new(ScopeData {
            vars: HashMap::new(),
            parent: Some(parent.clone()),
            global: false,
        }))
    }

    /// Declares `name` in `scope` with `value`.
    pub fn declare(&mut self, scope: &Scope, name: &Name, value: Value, mutable: bool) {
        if scope.borrow().global && mutable {
            // A `var` or function of the program: a property of the global object.
            self.global.set_own(Key::String(text(name)), value);
            return;
        }
        scope
            .borrow_mut()
            .vars
            .insert(name.clone(), Binding { value, mutable });
    }

    /// Declares `name` as `var` declares it: where it is not there already, undefined.
    fn declare_var(&mut self, scope: &Scope, name: &Name) {
        if scope.borrow().global {
            let key = Key::String(text(name));
            if self.global.own(&key).is_none() {
                self.global.set_own(key, Value::Undefined);
            }
            return;
        }
        scope
            .borrow_mut()
            .vars
            .entry(name.clone())
            .or_insert(Binding {
                value: Value::Undefined,
                mutable: true,
            });
    }

    /// The value of `name`, or a `ReferenceError`.
    pub fn lookup(&mut self, scope: &Scope, name: &Name) -> Res<Value> {
        match self.find(scope, name)? {
            Some(v) => Ok(v),
            None => Err(self.reference_error(&format!("{name} is not defined"))),
        }
    }

    /// The value of `name`, where it is defined.
    fn find(&mut self, scope: &Scope, name: &Name) -> Res<Option<Value>> {
        let mut at = scope.clone();
        loop {
            let next = {
                let s = at.borrow();
                if let Some(b) = s.vars.get(name) {
                    return Ok(Some(b.value.clone()));
                }
                if s.global {
                    break;
                }
                s.parent.clone()
            };
            match next {
                Some(p) => at = p,
                None => break,
            }
        }
        let key = Key::String(text(name));
        if self.has_property(&self.global.clone(), &key) {
            let global = Value::Object(self.global.clone());
            return Ok(Some(self.get(&global, &key)?));
        }
        Ok(None)
    }

    /// Sets `name` to `value` where it is defined (else on the global object, as sloppy code
    /// does).
    pub fn assign_name(&mut self, scope: &Scope, name: &Name, value: Value) -> Res<()> {
        let mut at = scope.clone();
        loop {
            let next = {
                let mut s = at.borrow_mut();
                if let Some(b) = s.vars.get_mut(name) {
                    if !b.mutable {
                        drop(s);
                        return Err(self.type_error("Assignment to constant variable."));
                    }
                    b.value = value;
                    return Ok(());
                }
                if s.global {
                    break;
                }
                s.parent.clone()
            };
            match next {
                Some(p) => at = p,
                None => break,
            }
        }
        let global = Value::Object(self.global.clone());
        self.set(&global, Key::String(text(name)), value)
    }

    /// A loop's or switch's statement, with its labels: whether a `break` or `continue` is its.
    fn looped(&mut self, st: &Stmt, labels: &[Name], scope: &Scope) -> Res<Flow> {
        // What a turn's ending means: go on (true), or leave with this flow.
        let after = |flow: Flow| -> Result<bool, Flow> {
            match flow {
                Flow::Normal => Ok(true),
                Flow::Continue(None) => Ok(true),
                Flow::Continue(Some(l)) if labels.contains(&l) => Ok(true),
                Flow::Break(None) => Err(Flow::Normal),
                Flow::Break(Some(l)) if labels.contains(&l) => Err(Flow::Normal),
                other => Err(other),
            }
        };
        match st {
            Stmt::While(test, body) => {
                while self.eval(test, scope)?.truthy() {
                    self.step()?;
                    if let Err(flow) = after(self.exec(body, scope)?) {
                        return Ok(flow);
                    }
                }
                Ok(Flow::Normal)
            }
            Stmt::DoWhile(body, test) => loop {
                self.step()?;
                if let Err(flow) = after(self.exec(body, scope)?) {
                    return Ok(flow);
                }
                if !self.eval(test, scope)?.truthy() {
                    return Ok(Flow::Normal);
                }
            },
            Stmt::For {
                init,
                test,
                update,
                body,
            } => {
                // `let` in the head: each turn's own copy of the names, as closures see them.
                let per_turn: Vec<Name> = match init.as_deref() {
                    Some(Stmt::Var(VarKind::Let | VarKind::Const, decls)) => {
                        let mut names = Vec::new();
                        for (p, _) in decls {
                            pattern_names(p, &mut names);
                        }
                        names
                    }
                    _ => Vec::new(),
                };
                let mut turn = if per_turn.is_empty() {
                    scope.clone()
                } else {
                    Interp::scope_in(scope)
                };
                if let Some(init) = init {
                    if !per_turn.is_empty() {
                        self.hoist(std::slice::from_ref(init), &turn, false)?;
                    }
                    self.exec(init, &turn)?;
                }
                loop {
                    self.step()?;
                    if let Some(test) = test {
                        if !self.eval(test, &turn)?.truthy() {
                            return Ok(Flow::Normal);
                        }
                    }
                    if let Err(flow) = after(self.exec(body, &turn)?) {
                        return Ok(flow);
                    }
                    if !per_turn.is_empty() {
                        let next = Interp::scope_in(scope);
                        for name in &per_turn {
                            let v = self.lookup(&turn, name)?;
                            next.borrow_mut().vars.insert(
                                name.clone(),
                                Binding {
                                    value: v,
                                    mutable: true,
                                },
                            );
                        }
                        turn = next;
                    }
                    if let Some(update) = update {
                        self.eval(update, &turn)?;
                    }
                }
            }
            Stmt::ForIn {
                left,
                right,
                body,
                of,
            } => {
                let subject = self.eval(right, scope)?;
                let mut items: Box<dyn Iterator<Item = Res<Value>>> = if *of {
                    self.iterate(subject)?
                } else {
                    let keys = self.for_in_keys(&subject)?;
                    Box::new(keys.into_iter().map(Ok))
                };
                loop {
                    let item = match items.next() {
                        None => return Ok(Flow::Normal),
                        Some(item) => item?,
                    };
                    self.step()?;
                    let turn = Interp::scope_in(scope);
                    match left {
                        ForTarget::Declare(kind, pattern) => {
                            if *kind == VarKind::Var {
                                self.bind(pattern, item, scope, None)?;
                            } else {
                                self.bind(pattern, item, &turn, Some(*kind))?;
                            }
                        }
                        ForTarget::Assign(pattern) => self.bind(pattern, item, scope, None)?,
                    }
                    if let Err(flow) = after(self.exec(body, &turn)?) {
                        return Ok(flow);
                    }
                }
            }
            Stmt::Switch(value, cases) => self.switched(value, cases, labels, scope),
            _ => self.exec(st, scope),
        }
    }

    /// A `switch` statement, with its labels: whether a `break` is its.
    fn switched(
        &mut self,
        value: &Expr,
        cases: &[(Option<Expr>, Vec<Stmt>)],
        labels: &[Name],
        scope: &Scope,
    ) -> Res<Flow> {
        let v = self.eval(value, scope)?;
        let inner = Interp::scope_in(scope);
        for (_, body) in cases {
            self.hoist(body, &inner, false)?;
        }
        let mut matched = None;
        for (i, (test, _)) in cases.iter().enumerate() {
            if let Some(test) = test {
                if self.eval(test, &inner)?.strict_equals(&v) {
                    matched = Some(i);
                    break;
                }
            }
        }
        let start = matched.or_else(|| cases.iter().position(|(t, _)| t.is_none()));
        let Some(start) = start else {
            return Ok(Flow::Normal);
        };
        for (_, body) in &cases[start..] {
            match self.exec_all(body, &inner)? {
                Flow::Normal => {}
                Flow::Break(None) => return Ok(Flow::Normal),
                Flow::Break(Some(l)) if labels.contains(&l) => return Ok(Flow::Normal),
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }
}

impl Default for Interp {
    fn default() -> Self {
        Interp::new()
    }
}

thread_local! {
    /// How many interpreters are alive on this thread: their objects are freed as the last goes.
    static LIVE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Drop for Interp {
    /// The last interpreter on its thread breaks every cycle among the objects made there, so
    /// they are freed (`object::free_all`): `Rc` frees no cycle, and each run left all its objects.
    fn drop(&mut self) {
        let left = LIVE.with(|live| {
            live.set(live.get().saturating_sub(1));
            live.get()
        });
        if left == 0 {
            self.frames.clear();
            self.jobs.clear();
            crate::object::free_all();
        }
    }
}

/// An object literal's property (named apart from the object model's [`Prop`]).
pub use crate::ast::Prop as Prop_;
