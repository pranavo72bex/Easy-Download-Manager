// Copyright (C) 2026 pranavo72bex and the EDM contributors.
// SPDX-License-Identifier: GPL-3.0-or-later
// Part of Easy Download Manager (EDM): GNU General Public License v3.0 or later,
// with the attribution term in NOTICE. See the LICENSE and NOTICE files.

//! Programs written to break the interpreter. Each must end in time with an answer or an error of
//! the language: a panic loses the answer, and memory or stack that runs out stops all of EDM.

use std::time::{Duration, Instant};

/// Runs `program` as EDM does; its answer or what it threw.
fn ends(program: &str) -> String {
    let started = Instant::now();
    let said = match edm_js::evaluate("", program, Duration::from_secs(1)) {
        Ok(said) | Err(said) => said,
    };
    let shown: String = program.chars().take(100).collect();
    assert!(!said.contains("stopped unexpectedly"), "{shown}");
    assert!(started.elapsed() < Duration::from_secs(20), "{shown}");
    said
}

#[test]
fn a_program_that_fills_the_memory_is_stopped() {
    for program in [
        "'abc'.padStart(1e16)",
        "'abc'.repeat(1e9)",
        "new Array(4294967295).fill(0)",
        "new Uint8Array(1e12)",
        "(()=>{let a=[];a.length=4294967295;return a})()",
        "Object.defineProperty([],'length',{value:4294967295})",
        "Array.prototype.join.call({length:1e19})",
        "(()=>{let s='x';for(;;)s+=s})()",
        "(()=>{let a=[1];for(;;)a.push(...a)})()",
        "(()=>{let a=['x'.repeat(1e6)];for(let i=0;i<20;i++)a=[a,a];return JSON.stringify(a)})()",
    ] {
        let said = ends(program);
        assert!(said.contains("RangeError"), "{program} {said:.90}");
    }
    // Small pieces, held: stopped by what they come to, or by the time.
    for program in [
        "(()=>{let a=[],i=0;for(;;)a.push('x'.repeat(10000)+i++)})()",
        "(()=>{let a=[],b=new Array(60000).fill(1);for(;;)a.push([...b])})()",
        "(()=>{let a=[],i=0;for(;;)a.push((s=>()=>s)('x'.repeat(100000)+i++))})()",
    ] {
        let said = ends(program);
        assert!(said.contains("RangeError"), "{program} {said:.90}");
    }
}

#[test]
fn a_program_that_lets_go_of_what_it_builds_is_not_stopped() {
    let program = "(()=>{let n=0;for(let i=0;i<600;i++)n+='x'.repeat(1000000).length;return n})()";
    let said = edm_js::evaluate("", program, Duration::from_secs(60));
    assert_eq!(said.as_deref(), Ok("600000000"));
}

#[test]
fn nesting_does_not_run_out_of_stack() {
    for open in [
        "(", "[", "{a:", "!", "a=>", "new ", "1?", "2**", "`${", "a:", "if(1)",
    ] {
        ends(&format!("x={}", open.repeat(200_000)));
        ends(&open.repeat(200_000));
    }
    for more in ["+1", ".a", "()", "&&1", "?1:1"] {
        ends(&format!("let a=1;a{}", more.repeat(200_000)));
    }
    for program in [
        "new RegExp('('.repeat(1e6))",
        "new RegExp('(?:'.repeat(1e5)+'a'+')*'.repeat(1e5)).test('aaa')",
        "JSON.parse('['.repeat(1e6))",
        "(()=>{let a={};for(let i=0;i<20000;i++)a={a};return JSON.stringify(a)})()",
        "(()=>{let a=[];for(let i=0;i<100000;i++)a=[a];return a.flat(Infinity)})()",
        "(()=>{let a=null;for(let i=0;i<100000;i++)a={a};a=null;return 1})()",
        "(()=>{let f=()=>1;for(let i=0;i<10000;i++)f=f.bind(null);return f()})()",
        "(()=>{let p=()=>1;for(let i=0;i<100000;i++)p=new Proxy(p,{});return p()})()",
    ] {
        ends(program);
    }
}

#[test]
fn numbers_at_the_edge_are_the_languages_errors() {
    let least = "(-(2n**126n)*2n)";
    for program in [
        format!("{least}/-1n"),
        format!("{least}%-1n"),
        format!("-{least}"),
        format!("1n<<{least}"),
        format!("1n>>{least}"),
        format!("(()=>{{let a={least};a--;return a}})()"),
        "(1).toExponential(1e300)".into(),
        "new Uint8Array(4).set([1,2],1e300)".into(),
        "new DataView(new ArrayBuffer(16)).getUint32(1e300)".into(),
    ] {
        ends(&program);
    }
    assert_eq!(ends("String(1n<<100n>>98n)"), "4");
    assert_eq!(ends("String(-5n>>1n)"), "-3");
}

#[test]
fn an_array_made_shorter_and_a_ring_of_prototypes() {
    let program =
        "(()=>{let a=[1,2,3,4];return a.splice({valueOf(){a.length=0;return 1}},2).length})()";
    assert_eq!(ends(program), "0");
    let ring =
        "(()=>{let a={},b={};Object.setPrototypeOf(a,b);Object.setPrototypeOf(b,a);return a.x})()";
    assert!(ends(ring).contains("TypeError"));
    let said = ends("(()=>{let a={};a.__proto__=a;return a.x})()");
    assert!(said.contains("TypeError"), "{said}");
    let changed = "(()=>{let p=new Proxy({},{get(t,k,r){Object.setPrototypeOf(r,null);return 7}});return p.x})()";
    assert_eq!(ends(changed), "7");
}

#[test]
fn a_setter_is_called_with_what_is_set_and_a_getter_is_not() {
    let own = "(()=>{let n=0;let o={get x(){n+=100;return n},set x(v){n+=v}};o.x=5;return n})()";
    assert_eq!(ends(own), "5");
    let inherited = "(()=>{class A{set x(v){this.y=v}}let a=new A();a.x=6;return a.y})()";
    assert_eq!(ends(inherited), "6");
    let read_only = "(()=>{let n=0;let o={get x(){n++;return 1}};o.x=5;return n})()";
    assert_eq!(ends(read_only), "0");
}
