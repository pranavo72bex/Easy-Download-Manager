// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! An object: its properties in the order the language gives them (integer keys first, then
//! the rest as they were added), its prototype, and what a built-in object carries inside (an
//! array's elements, a function's code, a map's entries).
//!
//! Objects are shared (`Rc`) and changed in place (`RefCell`). `Rc` frees no cycle (a
//! constructor and its prototype, a closure and the scope it closes over), so every object is
//! listed as it is made ([`MADE`]), and as the last interpreter on its thread is dropped every
//! one still alive is emptied ([`free_all`]), which breaks them all: EDM runs a program once and
//! is done with it. Each run left all its objects behind, 1.5 MB for an empty program (the
//! nightly fuzz run's leak report).

use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

use crate::ast;
use crate::lexer::Text;
use crate::value::{Key, Value};

/// A shared object.
#[derive(Clone)]
pub struct Obj(pub Rc<RefCell<Object>>);

impl std::fmt::Debug for Obj {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[object {:p}]", Rc::as_ptr(&self.0))
    }
}

/// Every object made on this thread that may still be alive, and the length past which the
/// dead are let go of (each keeps its allocation while it is listed).
struct Made {
    all: Vec<Weak<RefCell<Object>>>,
    prune_at: usize,
}

thread_local! {
    /// The objects made on this thread, for [`free_all`].
    static MADE: RefCell<Made> = const { RefCell::new(Made { all: Vec::new(), prune_at: 1024 }) };
}

/// Empties every object made on this thread that is still alive, breaking every cycle among
/// them, so each is freed: called as the last interpreter on the thread is dropped. An object
/// kept past that reads as an empty one.
pub(crate) fn free_all() {
    let listed = MADE.with(|made| std::mem::take(&mut made.borrow_mut().all));
    // All held at once first, so emptying one frees nothing while the rest are emptied (one
    // freed in the middle would free a long chain behind it recursively).
    let alive: Vec<Rc<RefCell<Object>>> = listed.iter().filter_map(Weak::upgrade).collect();
    drop(listed);
    let insides: Vec<Object> = alive
        .iter()
        .filter_map(|object| {
            let mut object = object.try_borrow_mut().ok()?;
            Some(std::mem::replace(&mut *object, Object::empty()))
        })
        .collect();
    drop(alive);
    drop(insides);
}

/// About how many bytes the objects alive on this thread hold.
pub(crate) fn held() -> usize {
    let alive: Vec<Rc<RefCell<Object>>> = MADE.with(|made| {
        let made = made.borrow();
        made.all.iter().filter_map(Weak::upgrade).collect()
    });
    alive
        .iter()
        .filter_map(|object| Some(object.try_borrow().ok()?.holds()))
        .fold(0, usize::saturating_add)
}

/// The bytes of a string, shared among all that hold it.
fn text_holds(s: &Text) -> usize {
    size_of_val::<[u16]>(s) / Rc::strong_count(s)
}

fn value_holds(v: &Value) -> usize {
    size_of::<Value>()
        + match v {
            Value::String(s) => text_holds(s),
            _ => 0,
        }
}

/// What an object held: its prototype, properties and inside.
type Insides = (Option<Obj>, Props, Class);

thread_local! {
    /// What objects freed while another is being freed held, for that one to let go of; none
    /// where no object is being freed.
    static FREEING: RefCell<Option<Vec<Insides>>> = const { RefCell::new(None) };
}

impl Drop for Object {
    /// Lets go of what the object held in turn, not one inside another: a long chain of objects
    /// would run out of stack.
    fn drop(&mut self) {
        let insides = (
            self.proto.take(),
            std::mem::take(&mut self.props),
            std::mem::replace(&mut self.class, Class::Ordinary),
        );
        let first = FREEING.with(|freeing| {
            let mut freeing = freeing.borrow_mut();
            match &mut *freeing {
                Some(waiting) => {
                    waiting.push(insides);
                    None
                }
                None => {
                    *freeing = Some(Vec::new());
                    Some(insides)
                }
            }
        });
        let mut next = first;
        while let Some(insides) = next {
            drop(insides);
            next = FREEING.with(|freeing| {
                let mut freeing = freeing.borrow_mut();
                let waiting = freeing.as_mut().and_then(Vec::pop);
                if waiting.is_none() {
                    *freeing = None;
                }
                waiting
            });
        }
    }
}

impl Object {
    /// About how many bytes it holds, other objects not counted.
    fn holds(&self) -> usize {
        let props = self.props.order.iter().flatten().map(|(key, prop)| {
            let name = match key {
                Key::String(s) => text_holds(s),
                _ => 0,
            };
            let value = match &prop.slot {
                Slot::Data(v) | Slot::ReadOnly(v) => value_holds(v),
                Slot::Accessor(..) => 0,
            };
            size_of::<(Key, Prop)>() + name + value
        });
        let inside: usize = match &self.class {
            Class::Array(items) => items.iter().map(value_holds).sum(),
            Class::String(s) => text_holds(s),
            Class::Map(entries)
            | Class::Set(entries)
            | Class::WeakMap(entries)
            | Class::WeakSet(entries) => entries
                .list
                .iter()
                .flatten()
                .map(|(k, v)| value_holds(k) + value_holds(v))
                .sum(),
            Class::Bytes(b) => b.buffer.borrow().len() / Rc::strong_count(&b.buffer),
            Class::Function(Func::Script(f)) => {
                let names: usize = f.scope.borrow().values().map(value_holds).sum();
                names / Rc::strong_count(&f.scope)
            }
            Class::Function(Func::Bound { args, .. }) => args.iter().map(value_holds).sum(),
            _ => 0,
        };
        size_of::<Object>() + props.sum::<usize>() + inside
    }

    /// An ordinary object with nothing in it.
    fn empty() -> Object {
        Object {
            proto: None,
            props: Props::default(),
            class: Class::Ordinary,
            extensible: true,
        }
    }
}

impl Obj {
    /// A new object with `proto` and inner `class`.
    pub fn new(proto: Option<Obj>, class: Class) -> Obj {
        let object = Rc::new(RefCell::new(Object {
            proto,
            props: Props::default(),
            class,
            extensible: true,
        }));
        MADE.with(|made| {
            let mut made = made.borrow_mut();
            made.all.push(Rc::downgrade(&object));
            if made.all.len() >= made.prune_at {
                made.all.retain(|object| object.strong_count() > 0);
                made.prune_at = (made.all.len() * 2).max(1024);
            }
        });
        Obj(object)
    }

    /// The object, to read.
    pub fn borrow(&self) -> Ref<'_, Object> {
        self.0.borrow()
    }

    /// The object, to change.
    pub fn borrow_mut(&self) -> RefMut<'_, Object> {
        self.0.borrow_mut()
    }

    /// A `Proxy`'s target and handler.
    pub fn proxied(&self) -> Option<(Obj, Obj)> {
        match &self.borrow().class {
            Class::Proxy(target, handler) => Some((target.clone(), handler.clone())),
            _ => None,
        }
    }

    /// Changes the prototype; false, and nothing changed, where that would make a ring, which
    /// a look along the prototypes would follow without end.
    pub fn set_proto(&self, proto: Option<Obj>) -> bool {
        let mut at = proto.clone();
        while let Some(o) = at {
            if o.same(self) {
                return false;
            }
            at = o.proto();
        }
        self.borrow_mut().proto = proto;
        true
    }

    /// The same object as `other`.
    pub fn same(&self, other: &Obj) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// Whether it can be called.
    pub fn is_callable(&self) -> bool {
        matches!(self.borrow().class, Class::Function(_))
    }

    /// Its prototype.
    pub fn proto(&self) -> Option<Obj> {
        self.borrow().proto.clone()
    }

    /// Its own property `key`, plainly.
    pub fn own(&self, key: &Key) -> Option<Prop> {
        let me = self.borrow();
        if let Class::Array(items) = &me.class {
            if let Some(i) = key.as_index() {
                return items
                    .get(i)
                    .map(|v| Prop::data(v.clone(), true, true, true));
            }
            if *key == Key::str("length") {
                return Some(Prop::data(
                    Value::Number(items.len() as f64),
                    true,
                    false,
                    false,
                ));
            }
        }
        if let Class::String(s) = &me.class {
            if let Some(i) = key.as_index() {
                return s
                    .get(i)
                    .map(|c| Prop::data(Value::String(vec![*c].into()), false, true, false));
            }
            if *key == Key::str("length") {
                return Some(Prop::data(
                    Value::Number(s.len() as f64),
                    false,
                    false,
                    false,
                ));
            }
        }
        if let Class::Bytes(b) = &me.class {
            if (1..10).contains(&b.kind) {
                if let Some(i) = key.as_index() {
                    return b
                        .get(i)
                        .map(|n| Prop::data(Value::Number(n), true, true, false));
                }
            }
        }
        me.props.get(key).cloned()
    }

    /// Sets an own data property, writable, enumerable and configurable (as `o.k = v` makes
    /// one).
    pub fn set_own(&self, key: Key, value: Value) {
        self.define(key, Prop::data(value, true, true, true));
    }

    /// Sets an own data property that `for … in` and `Object.keys` do not list (as the built-in
    /// objects' methods are).
    pub fn set_hidden(&self, key: Key, value: Value) {
        self.define(key, Prop::data(value, true, false, true));
    }

    /// Defines an own property as given.
    pub fn define(&self, key: Key, prop: Prop) {
        let mut me = self.borrow_mut();
        if let Class::Array(items) = &mut me.class {
            if let Some(i) = key.as_index() {
                if let Slot::Data(value) = &prop.slot {
                    let value = value.clone();
                    if i < items.len() {
                        items[i] = value;
                        return;
                    }
                    // A little past the end grows the array; far past it, holes are filled with
                    // undefined (EDM meets no sparse arrays it must keep sparse).
                    if i <= items.len() + 1_000_000 {
                        items.resize(i, Value::Undefined);
                        items.push(value);
                        return;
                    }
                }
            }
            if key == Key::str("length") {
                if let Slot::Data(Value::Number(n)) = prop.slot {
                    items.resize(n.max(0.0) as usize, Value::Undefined);
                    return;
                }
            }
        }
        if let Class::Bytes(b) = &me.class {
            if (1..10).contains(&b.kind) {
                if let Some(i) = key.as_index() {
                    if let Slot::Data(Value::Number(n)) = &prop.slot {
                        b.set(i, *n);
                    }
                    return;
                }
            }
        }
        me.props.insert(key, prop);
    }

    /// Deletes an own property; whether it is gone.
    pub fn delete(&self, key: &Key) -> bool {
        let mut me = self.borrow_mut();
        if let Class::Array(items) = &mut me.class {
            if let Some(i) = key.as_index() {
                if i + 1 == items.len() {
                    // The last one: undefined there; the length stays, as the language keeps it.
                    items[i] = Value::Undefined;
                } else if i < items.len() {
                    items[i] = Value::Undefined;
                }
                return true;
            }
        }
        match me.props.get(key) {
            Some(p) if !p.configurable => false,
            Some(_) => {
                me.props.remove(key);
                true
            }
            None => true,
        }
    }

    /// Its own keys in the language's order: integer keys ascending, then strings as added,
    /// then symbols as added. Only the enumerable ones where `enumerable_only`.
    pub fn own_keys(&self, enumerable_only: bool) -> Vec<Key> {
        let me = self.borrow();
        let mut ints: Vec<(usize, Key)> = Vec::new();
        let mut strings = Vec::new();
        let mut symbols = Vec::new();
        match &me.class {
            Class::Array(items) => {
                ints.extend((0..items.len()).map(|i| (i, Key::index(i))));
                if !enumerable_only {
                    strings.push(Key::str("length"));
                }
            }
            Class::Bytes(b) if (1..10).contains(&b.kind) => {
                ints.extend((0..b.length).map(|i| (i, Key::index(i))));
            }
            Class::String(s) => {
                ints.extend((0..s.len()).map(|i| (i, Key::index(i))));
                if !enumerable_only {
                    strings.push(Key::str("length"));
                }
            }
            _ => {}
        }
        for (key, prop) in me.props.iter() {
            if enumerable_only && !prop.enumerable {
                continue;
            }
            match key {
                Key::Symbol(_) => symbols.push(key.clone()),
                Key::String(_) => match key.as_index() {
                    Some(i) => ints.push((i, key.clone())),
                    None => strings.push(key.clone()),
                },
            }
        }
        ints.sort_by_key(|(i, _)| *i);
        let mut out: Vec<Key> = ints.into_iter().map(|(_, k)| k).collect();
        out.extend(strings);
        out.extend(symbols);
        out
    }
}

/// An object's data.
pub struct Object {
    /// Its prototype.
    pub proto: Option<Obj>,
    /// Its own properties (an array's elements and a string's characters are in `class`).
    pub props: Props,
    /// What it is inside.
    pub class: Class,
    /// Properties can be added (`Object.preventExtensions` makes it not).
    pub extensible: bool,
}

/// What an object is inside.
pub enum Class {
    /// A plain object.
    Ordinary,
    /// An array's elements (holes read as undefined).
    Array(Vec<Value>),
    /// A function.
    Function(Func),
    /// An error (its `stack` is not kept).
    Error,
    /// `new Boolean(…)`
    Boolean(bool),
    /// `new Number(…)`
    Number(f64),
    /// `new String(…)`
    String(Text),
    /// `Object(symbol)`
    Symbol(Rc<crate::value::Symbol>),
    /// `Object(bigint)`
    BigInt(i128),
    /// A date: milliseconds since 1970 (what `new Date()` reads is the clock, which a program
    /// here does not have: it is 0).
    Date(f64),
    /// A pattern: its source, flags, compiled form, and `lastIndex` in the properties.
    RegExp(Rc<crate::regexp::Regex>),
    /// A `Map`'s entries, in the order they were set.
    Map(Entries),
    /// A `Set`'s values, in the order they were added.
    Set(Entries),
    /// A `WeakMap` (held strongly: nothing is collected while a program runs).
    WeakMap(Entries),
    /// A `WeakSet`.
    WeakSet(Entries),
    /// A function's `arguments`.
    Arguments,
    /// An iterator the built-in objects make: what it walks and where it is.
    Iterator(IterState),
    /// A promise: its state, and what runs when it settles.
    Promise(crate::promise::PromiseState),
    /// An `ArrayBuffer`'s or a typed array's bytes.
    Bytes(crate::typed::Bytes),
    /// A `Proxy`'s target and handler.
    Proxy(Obj, Obj),
}

/// A `Map`'s or `Set`'s entries, in order, a deleted one left as `None` so iterators keep their
/// place.
#[derive(Default)]
pub struct Entries {
    /// Each entry, a key and a value (a `Set`'s value is its key).
    pub list: Vec<Option<(Value, Value)>>,
}

impl Entries {
    /// Where `key` is.
    pub fn find(&self, key: &Value) -> Option<usize> {
        self.list
            .iter()
            .position(|e| e.as_ref().is_some_and(|(k, _)| k.same_value_zero(key)))
    }

    /// How many entries there are.
    pub fn size(&self) -> usize {
        self.list.iter().filter(|e| e.is_some()).count()
    }
}

/// What a built-in iterator walks.
pub enum IterState {
    /// An array's (or array-like's) keys, values or entries.
    Array {
        /// What is walked.
        of: Value,
        /// The next index.
        at: usize,
        /// 0 keys, 1 values, 2 entries.
        kind: u8,
        /// Walked to its end.
        done: bool,
    },
    /// A string's characters (whole code points).
    String {
        /// The string.
        of: Text,
        /// The next unit.
        at: usize,
    },
    /// A `Map`'s or `Set`'s entries.
    Entries {
        /// The map or set.
        of: Obj,
        /// The next entry.
        at: usize,
        /// 0 keys, 1 values, 2 entries.
        kind: u8,
    },
    /// A pattern's matches (`matchAll`).
    Matches {
        /// The pattern.
        pattern: Obj,
        /// The string.
        of: Text,
        /// Walked to its end.
        done: bool,
    },
}

/// A function: written in the program, built in, or bound.
pub enum Func {
    /// Written in the program.
    Script(Rc<ScriptFunc>),
    /// Built in: the Rust that runs it.
    Native(Native),
    /// `f.bind(this, …args)`
    Bound {
        /// The function bound.
        target: Obj,
        /// Its `this`.
        this: Value,
        /// The arguments put first.
        args: Vec<Value>,
    },
}

/// A built-in function's code: given the interpreter, `this`, the arguments, and the object
/// `new` made (none where it is called plainly).
pub type NativeFn =
    fn(&mut crate::interp::Interp, &Value, &[Value], Option<&Obj>) -> crate::interp::Res<Value>;

/// A built-in function.
#[derive(Clone)]
pub struct Native {
    /// The code.
    pub run: NativeFn,
    /// Whether `new` can make an object with it.
    pub constructor: bool,
    /// What it carries (a promise's resolve function carries its promise).
    pub data: Option<Value>,
}

/// A function written in the program, with the scope it was made in.
pub struct ScriptFunc {
    /// Its code.
    pub code: Rc<ast::Function>,
    /// The scope it closes over.
    pub scope: crate::interp::Scope,
    /// An arrow's `this` (the surrounding function's).
    pub this: Option<Value>,
    /// A method's object, where `super` looks.
    pub home: Option<Obj>,
    /// A class's constructor: its class (for its fields), and whether it extends another.
    pub class: Option<ClassInfo>,
}

/// What a class's constructor knows of its class.
pub struct ClassInfo {
    /// The class's code.
    pub code: Rc<ast::Class>,
    /// It extends another (its `this` comes from `super()`).
    pub derived: bool,
    /// The scope its fields' values are worked out in.
    pub scope: crate::interp::Scope,
    /// The class's prototype (for its fields' methods' `super`).
    pub prototype: Obj,
}

/// A property: a value or a getter and setter, and its flags.
#[derive(Clone)]
pub struct Prop {
    /// What it holds.
    pub slot: Slot,
    /// `for … in` and `Object.keys` list it.
    pub enumerable: bool,
    /// It can be deleted and redefined.
    pub configurable: bool,
}

/// A property's value, or its getter and setter.
#[derive(Clone)]
pub enum Slot {
    /// A value, and whether it can be changed.
    Data(Value),
    /// A data property that cannot be changed.
    ReadOnly(Value),
    /// A getter and a setter.
    Accessor(Option<Obj>, Option<Obj>),
}

impl Prop {
    /// A data property.
    pub fn data(value: Value, writable: bool, enumerable: bool, configurable: bool) -> Prop {
        Prop {
            slot: if writable {
                Slot::Data(value)
            } else {
                Slot::ReadOnly(value)
            },
            enumerable,
            configurable,
        }
    }

    /// Whether its value can be changed.
    pub fn writable(&self) -> bool {
        matches!(self.slot, Slot::Data(_))
    }
}

/// Properties in the order they were added, found by key.
#[derive(Default)]
pub struct Props {
    order: Vec<Option<(Key, Prop)>>,
    at: HashMap<Key, usize>,
    removed: usize,
}

impl Props {
    /// The property `key`.
    pub fn get(&self, key: &Key) -> Option<&Prop> {
        let i = *self.at.get(key)?;
        self.order[i].as_ref().map(|(_, p)| p)
    }

    /// Sets `key` (in its place where it is there, else last).
    pub fn insert(&mut self, key: Key, prop: Prop) {
        if let Some(&i) = self.at.get(&key) {
            if let Some((_, p)) = self.order[i].as_mut() {
                *p = prop;
                return;
            }
        }
        self.at.insert(key.clone(), self.order.len());
        self.order.push(Some((key, prop)));
    }

    /// Removes `key`.
    pub fn remove(&mut self, key: &Key) {
        if let Some(i) = self.at.remove(key) {
            self.order[i] = None;
            self.removed += 1;
            // Room taken back once most of the list is gone.
            if self.removed > 32 && self.removed * 2 > self.order.len() {
                let kept: Vec<_> = self.order.drain(..).flatten().collect();
                self.at.clear();
                self.removed = 0;
                for (key, prop) in kept {
                    self.at.insert(key.clone(), self.order.len());
                    self.order.push(Some((key, prop)));
                }
            }
        }
    }

    /// Every property, in the order added.
    pub fn iter(&self) -> impl Iterator<Item = (&Key, &Prop)> {
        self.order.iter().flatten().map(|(k, p)| (k, p))
    }
}
