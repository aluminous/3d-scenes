//! Moves chosen variables of a WGSL shader to half precision (f16), and with them whatever is worked out from them alone.
//! usage: halve in.wgsl out.wgsl function:var,var,... [function:...]      `*:a,b` names variables of the module
//!
//! The rule is that of `mediump` in GLSL ES: an operation is done in the higher precision of its operands. Numbers, texture reads and
//! uniforms fit in with either. Functions still take and return full precision.
//! It knows what the scene's shaders use, and stops at anything else.
use naga::*;
use std::collections::{HashMap, HashSet};
type H = Handle<Expression>;

#[derive(Clone, Copy)]
struct Forms { full: Option<H>, half: Option<H> } // a value that is no float has only `full`

fn halved(types: &mut UniqueArena<Type>, ty: Handle<Type>) -> Option<Handle<Type>> {
    let f = |s: Scalar| (s == Scalar::F32).then_some(Scalar::F16);
    let inner = match types[ty].inner {
        TypeInner::Scalar(s) => TypeInner::Scalar(f(s)?),
        TypeInner::Vector { size, scalar } => TypeInner::Vector { size, scalar: f(scalar)? },
        TypeInner::Matrix { columns, rows, scalar } => TypeInner::Matrix { columns, rows, scalar: f(scalar)? },
        _ => return None,
    };
    Some(types.insert(Type { name: None, inner }, Span::UNDEFINED))
}

struct Work<'a> { types: &'a mut UniqueArena<Type>, constants: &'a Arena<Constant>, consts: &'a Arena<Expression>, globals: &'a Arena<GlobalVariable>, small: &'a HashSet<Handle<GlobalVariable>>, float: Vec<bool>, local: HashSet<Handle<LocalVariable>>, old: Arena<Expression>, new: Arena<Expression>, map: Vec<Forms> }

impl Work<'_> {
    fn add(&mut self, e: Expression) -> H { self.new.append(e, Span::UNDEFINED) }
    fn cast(&mut self, expr: H, target: Scalar) -> H { self.add(Expression::As { expr, target }) }
    fn full(&mut self, h: H) -> H { let f = self.map[h.index()]; f.full.unwrap_or_else(|| self.cast(f.half.unwrap(), Scalar::F32)) }
    fn half(&mut self, h: H) -> H { let f = self.map[h.index()]; f.half.unwrap_or_else(|| self.cast(f.full.unwrap(), Scalar::F16)) }
    fn any(&self, h: H) -> H { let f = self.map[h.index()]; f.full.or(f.half).unwrap() }
    /// The operands in one precision, or in both when they go with either.
    fn both(&mut self, args: &[H], mut make: impl FnMut(&mut Self, &[H], bool) -> Expression) -> Forms {
        let f: Vec<_> = args.iter().map(|h| self.map[h.index()]).collect();
        let (full, half) = (f.iter().all(|f| f.full.is_some()), f.iter().all(|f| f.half.is_some()));
        let go = |s: &mut Self, small: bool, make: &mut dyn FnMut(&mut Self, &[H], bool) -> Expression| { let a: Vec<_> = args.iter().map(|&h| if small { s.half(h) } else { s.full(h) }).collect(); let e = make(s, &a, small); s.add(e) };
        let full = if full || !half { Some(go(self, false, &mut make)) } else { None };
        Forms { full, half: if half { Some(go(self, true, &mut make)) } else { None } }
    }
    fn number(&mut self, h: H) -> Option<H> { // a constant of the module, in half precision
        match self.consts[h].clone() {
            Expression::Literal(Literal::F32(v)) => small(v).map(|l| self.add(Expression::Literal(l))),
            Expression::Constant(c) => self.number(self.constants[c].init),
            Expression::Compose { ty, components } => { let ty = halved(self.types, ty)?; let components = components.into_iter().map(|c| self.number(c)).collect::<Option<_>>()?; Some(self.add(Expression::Compose { ty, components })) }
            Expression::Splat { size, value } => { let value = self.number(value)?; Some(self.add(Expression::Splat { size, value })) }
            _ => None,
        }
    }
    fn root(&self, mut h: H) -> (Option<Handle<LocalVariable>>, Option<Handle<GlobalVariable>>, Option<u32>) {
        let mut member = None;
        loop { match self.old[h] { Expression::Access { base, .. } => h = base, Expression::AccessIndex { base, index } => { member = Some(index); h = base } Expression::LocalVariable(l) => return (Some(l), None, None), Expression::GlobalVariable(g) => return (None, Some(g), member), _ => return (None, None, None) } }
    }
    fn pointer_is_half(&self, h: H) -> bool { match self.root(h) { (Some(l), ..) => self.local.contains(&l), (_, Some(g), _) => self.small.contains(&g), _ => false } }
    fn either(&self, h: H) -> bool { // a uniform that is not a place or a time
        let (_, Some(g), Some(m)) = self.root(h) else { return false };
        if self.globals[g].space != AddressSpace::Uniform { return false; }
        let TypeInner::Struct { members, .. } = &self.types[self.globals[g].ty].inner else { return false };
        !["uCam", "pCam", "uT", "uShC", "uW1", "uW2", "uFrame", "uRes", "uCan", "uSq", "uSl", "uSr", "uI", "uJ"].contains(&members[m as usize].name.as_deref().unwrap_or("").trim_end_matches('_'))
    }
    fn convert(&mut self, h: H) {
        let e = self.old[h].clone();
        let float = self.float[h.index()];
        let one = |h: H| Forms { full: Some(h), half: None };
        let forms = match e {
            Expression::Literal(Literal::F32(v)) => { let half = small(v).map(|l| self.add(Expression::Literal(l))); Forms { full: Some(self.add(e)), half } }
            Expression::Constant(c) if float => { let half = self.number(self.constants[c].init); Forms { full: Some(self.add(e)), half } }
            Expression::ZeroValue(ty) if float => { let half = halved(self.types, ty).map(|t| self.add(Expression::ZeroValue(t))); Forms { full: Some(self.add(e)), half } }
            Expression::Compose { ty, components } if float => self.both(&components, |s, a, small| Expression::Compose { ty: if small { halved(s.types, ty).unwrap() } else { ty }, components: a.to_vec() }),
            Expression::Splat { size, value } if float => self.both(&[value], |_, a, _| Expression::Splat { size, value: a[0] }),
            Expression::Swizzle { size, vector, pattern } if float => self.both(&[vector], |_, a, _| Expression::Swizzle { size, vector: a[0], pattern }),
            Expression::Access { base, index } => { let i = self.any(index); if float { self.both(&[base], |_, a, _| Expression::Access { base: a[0], index: i }) } else { let b = self.any(base); one(self.add(Expression::Access { base: b, index: i })) } }
            Expression::AccessIndex { base, index } => if float { self.both(&[base], |_, a, _| Expression::AccessIndex { base: a[0], index }) } else { let b = self.any(base); one(self.add(Expression::AccessIndex { base: b, index })) },
            Expression::Load { pointer } => {
                let (p, small, either) = (self.any(pointer), self.pointer_is_half(pointer), self.either(pointer));
                let l = self.add(Expression::Load { pointer: p });
                if !float { one(l) } else if small { Forms { full: None, half: Some(l) } } else { Forms { full: Some(l), half: either.then(|| self.cast(l, Scalar::F16)) } }
            }
            Expression::ImageSample { image, sampler, gather, coordinate, array_index, offset, level, depth_ref, clamp_to_edge } => {
                let level = match level { SampleLevel::Exact(h) => SampleLevel::Exact(self.full(h)), SampleLevel::Bias(h) => SampleLevel::Bias(self.full(h)), l => l };
                assert!(array_index.is_none() && offset.is_none() && depth_ref.is_none());
                let (image, sampler, coordinate) = (self.any(image), self.any(sampler), self.full(coordinate));
                let l = self.add(Expression::ImageSample { image, sampler, gather, coordinate, array_index, offset, level, depth_ref, clamp_to_edge });
                Forms { full: Some(l), half: Some(self.cast(l, Scalar::F16)) }
            }
            Expression::ImageLoad { image, coordinate, array_index, sample, level } => {
                let (image, coordinate, level) = (self.any(image), self.any(coordinate), level.map(|h| self.any(h)));
                let l = self.add(Expression::ImageLoad { image, coordinate, array_index, sample, level });
                Forms { full: Some(l), half: Some(self.cast(l, Scalar::F16)) }
            }
            Expression::Unary { op, expr } => if float { self.both(&[expr], |_, a, _| Expression::Unary { op, expr: a[0] }) } else { let expr = self.any(expr); one(self.add(Expression::Unary { op, expr })) },
            Expression::Binary { op, left, right } => {
                if self.float[left.index()] || self.float[right.index()] {
                    let f = self.both(&[left, right], |_, a, _| Expression::Binary { op, left: a[0], right: a[1] });
                    if float { f } else { one(f.full.or(f.half).unwrap()) } // a comparison
                } else { let (left, right) = (self.any(left), self.any(right)); one(self.add(Expression::Binary { op, left, right })) }
            }
            Expression::Select { condition, accept, reject } => {
                let condition = self.any(condition);
                if float { self.both(&[accept, reject], |_, a, _| Expression::Select { condition, accept: a[0], reject: a[1] }) } else { let (accept, reject) = (self.any(accept), self.any(reject)); one(self.add(Expression::Select { condition, accept, reject })) }
            }
            Expression::Math { fun, arg, arg1, arg2, arg3 } => {
                let args: Vec<_> = [Some(arg), arg1, arg2, arg3].into_iter().flatten().collect();
                let make = |a: &[H]| Expression::Math { fun, arg: a[0], arg1: a.get(1).copied(), arg2: a.get(2).copied(), arg3: a.get(3).copied() };
                if self.float[arg.index()] { let f = self.both(&args, |_, a, _| make(a)); if float { f } else { one(f.full.or(f.half).unwrap()) } } else { let a: Vec<_> = args.iter().map(|&h| self.any(h)).collect(); one(self.add(make(&a))) }
            }
            Expression::Relational { fun, argument } => { let argument = self.any(argument); one(self.add(Expression::Relational { fun, argument })) }
            Expression::Derivative { axis, ctrl, expr } => { let expr = self.full(expr); one(self.add(Expression::Derivative { axis, ctrl, expr })) }
            Expression::As { expr, target } => {
                let expr = self.any(expr);
                let full = self.add(Expression::As { expr, target });
                Forms { full: Some(full), half: (target == Scalar::F32).then(|| self.add(Expression::As { expr, target: Scalar::F16 })) }
            }
            Expression::Literal(_) | Expression::Constant(_) | Expression::ZeroValue(_) | Expression::FunctionArgument(_) | Expression::GlobalVariable(_) | Expression::LocalVariable(_) | Expression::CallResult(_) => one(self.add(e)),
            Expression::Compose { ty, components } => { let components = components.iter().map(|&c| self.any(c)).collect(); one(self.add(Expression::Compose { ty, components })) }
            Expression::Splat { size, value } => { let value = self.any(value); one(self.add(Expression::Splat { size, value })) }
            Expression::Swizzle { size, vector, pattern } => { let vector = self.any(vector); one(self.add(Expression::Swizzle { size, vector, pattern })) }
            e => panic!("no rule for {e:?}"),
        };
        self.map[h.index()] = forms;
    }
    /// Runs `f` and puts what it added into scope first.
    fn emitting<T>(&mut self, out: &mut Block, f: impl FnOnce(&mut Self) -> T) -> T {
        let n = self.new.len() as u32;
        let r = f(self);
        if self.new.len() as u32 > n { out.push(Statement::Emit(Range::from_index_range(n..self.new.len() as u32, &self.new)), Span::UNDEFINED); }
        r
    }
    fn block(&mut self, b: Block) -> Block {
        let mut out = Block::new();
        for s in b.iter().cloned() {
            let s = match s {
                Statement::Emit(r) => { self.emitting(&mut out, |w| for h in r { w.convert(h) }); continue }
                Statement::Block(b) => Statement::Block(self.block(b)),
                Statement::If { condition, accept, reject } => Statement::If { condition: self.any(condition), accept: self.block(accept), reject: self.block(reject) },
                Statement::Loop { body, continuing, break_if } => { let (body, continuing) = (self.block(body), self.block(continuing)); Statement::Loop { body, continuing, break_if: break_if.map(|h| self.any(h)) } }
                Statement::Return { value } => { let value = value.map(|h| if self.float.get(h.index()) == Some(&true) { self.emitting(&mut out, |w| w.full(h)) } else { self.any(h) }); Statement::Return { value } }
                Statement::Store { pointer, value } => {
                    let small = self.pointer_is_half(pointer);
                    let value = if !self.float[value.index()] { self.any(value) } else { self.emitting(&mut out, |w| if small { w.half(value) } else { w.full(value) }) };
                    Statement::Store { pointer: self.any(pointer), value }
                }
                Statement::Call { function, arguments, result } => {
                    let arguments = arguments.into_iter().map(|h| if self.float[h.index()] { self.emitting(&mut out, |w| w.full(h)) } else { self.any(h) }).collect();
                    Statement::Call { function, arguments, result: result.map(|h| self.any(h)) }
                }
                Statement::Switch { selector, cases } => { let selector = self.any(selector); Statement::Switch { selector, cases: cases.into_iter().map(|c| SwitchCase { body: self.block(c.body), ..c }).collect() } }
                s @ (Statement::Break | Statement::Continue | Statement::Kill) => s,
                s => panic!("no rule for {s:?}"),
            };
            out.push(s, Span::UNDEFINED);
        }
        out
    }
}
fn small(v: f32) -> Option<Literal> { (v.abs() < 65504.0 && (v == 0.0 || v.abs() > 6.2e-5)).then(|| Literal::F16(half::f16::from_f32(v))) }
/// `q_3` is the generator's name for another `q`.
fn matches(names: &str, name: &Option<String>) -> bool { let Some(n) = name else { return false }; let base = n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_'); names.split(',').any(|w| w == n || w == base) }

fn emitted(b: &Block, set: &mut HashSet<H>) {
    for s in b.iter() { match s {
        Statement::Emit(r) => set.extend(r.clone()),
        Statement::Block(b) => emitted(b, set),
        Statement::If { accept, reject, .. } => { emitted(accept, set); emitted(reject, set) }
        Statement::Loop { body, continuing, .. } => { emitted(body, set); emitted(continuing, set) }
        Statement::Switch { cases, .. } => for c in cases { emitted(&c.body, set) },
        _ => {}
    } }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let text = std::fs::read_to_string(&a[0]).unwrap();
    let mut m = front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&text)));
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all()).validate(&m).unwrap();
    let want: HashMap<&str, &str> = a[2..].iter().map(|s| s.split_once(':').unwrap()).collect();
    let mut chosen = HashSet::new();
    for (h, g) in m.global_variables.iter_mut() {
        if g.space == AddressSpace::Private && want.get("*").is_some_and(|w| matches(w, &g.name)) {
            g.ty = halved(&mut m.types, g.ty).unwrap(); chosen.insert(h);
            if let Some(i) = g.init { let mut w = Work { types: &mut m.types, constants: &m.constants, consts: &m.global_expressions.clone(), globals: &Arena::new(), small: &HashSet::new(), float: vec![], local: HashSet::new(), old: Arena::new(), new: m.global_expressions.clone(), map: vec![] }; let n = w.number(i); let new = w.new; g.init = n; m.global_expressions = new; }
        }
    }
    let mut seen = 0;
    for (h, f) in m.functions.iter_mut() {
        let name = f.name.clone().unwrap_or_default();
        let list = want.get(name.as_str()).copied().unwrap_or("");
        if list.is_empty() && chosen.is_empty() { continue; }
        let float: Vec<bool> = f.expressions.iter().map(|(e, _)| matches!(info[h][e].ty.inner_with(&m.types), TypeInner::Scalar(Scalar::F32) | TypeInner::Vector { scalar: Scalar::F32, .. } | TypeInner::Matrix { scalar: Scalar::F32, .. })).collect();
        let mut local = HashSet::new();
        for (l, v) in f.local_variables.iter_mut() { if matches(list, &v.name) { if let Some(t) = halved(&mut m.types, v.ty) { v.ty = t; local.insert(l); seen += 1; } } }
        for w in list.split(',') { if !w.is_empty() && !f.local_variables.iter().any(|(_, v)| matches(w, &v.name)) { eprintln!("{name} has no {w}"); } }
        let old = std::mem::take(&mut f.expressions);
        let n = old.len();
        let mut set = HashSet::new(); emitted(&f.body, &mut set);
        let mut w = Work { types: &mut m.types, constants: &m.constants, consts: &m.global_expressions, globals: &m.global_variables, small: &chosen, float, local, old, new: Arena::new(), map: vec![Forms { full: None, half: None }; n] };
        let first: Vec<H> = w.old.iter().map(|(h, _)| h).filter(|h| !set.contains(h)).collect();
        for h in first { w.convert(h); }
        let body = std::mem::take(&mut f.body);
        let body = w.block(body);
        for (l, v) in f.local_variables.iter_mut() { if let Some(i) = v.init { let f = w.map[i.index()]; v.init = if w.local.contains(&l) { f.half } else { f.full }; assert!(v.init.is_some()); } }
        f.expressions = w.new; f.body = body; f.named_expressions.clear();
    }
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all()).validate(&m).unwrap_or_else(|e| panic!("{e:?}"));
    compact::compact(&mut m, compact::KeepUnused::No);
    drop(info);
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all()).validate(&m).unwrap();
    std::fs::write(&a[1], back::wgsl::write_string(&m, &info, back::wgsl::WriterFlags::empty()).unwrap()).unwrap();
    eprintln!("{}: {seen} variables in half precision", a[1]);
}
