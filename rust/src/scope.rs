// scope.cc / lookup.cc / item.cc,post.cc,xact.cc,account.cc `lookup`: expression scopes that answer
// names like `amount`, `payee`, `account`, `date`, `tag("x")` for a post / xact / account.
use crate::err::*;
use crate::expr::Scope;
use crate::journal::Journal;
use crate::opts::Opts;
use crate::value::Value;

/// Scope for one post (index into `j.posts`). `o` answers option lookups (`--foo` names).
pub struct PostScope2<'a> {
    pub j: &'a Journal,
    pub o: &'a Opts,
    pub post: usize,
}

impl<'a> Scope for PostScope2<'a> {
    fn lookup(&self, _name: &str) -> Option<Value> {
        None
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        crate::functions::call_builtin(name, args)
    }
}

/// Scope for one account (index into `j.accounts`).
pub struct AccountScope<'a> {
    pub j: &'a Journal,
    pub o: &'a Opts,
    pub account: usize,
}

impl<'a> Scope for AccountScope<'a> {
    fn lookup(&self, _name: &str) -> Option<Value> {
        None
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        crate::functions::call_builtin(name, args)
    }
}

/// Scope for one transaction.
pub struct XactScope<'a> {
    pub j: &'a Journal,
    pub o: &'a Opts,
    pub xact: usize,
}

impl<'a> Scope for XactScope<'a> {
    fn lookup(&self, _name: &str) -> Option<Value> {
        None
    }
    fn call(&self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        crate::functions::call_builtin(name, args)
    }
}

/// Evaluate `text` (a value expression) in `scope`.
pub fn eval_in(_text: &str, _scope: &dyn Scope) -> Out<Value> {
    not_yet("scope::eval_in")
}
