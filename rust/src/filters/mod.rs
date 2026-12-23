// Post-handler chain (filters.h / chain.cc). This file is FIXED: no task edits it.
// A report is `source posts -> handler -> handler -> ... -> sink`. Each handler owns the next one.
pub mod basic;
pub mod chain;
pub mod generate;
pub mod iterators;
pub mod subtotal;

use crate::err::Out;
use crate::report::RP;
use std::cell::RefCell;
use std::rc::Rc;

/// Shared output buffer. Handlers that print (format_posts, print_xacts, ...) append to it;
/// the command's `run` copies it into its `out: &mut String` at the end.
pub type OutBuf = Rc<RefCell<String>>;

pub fn new_out() -> OutBuf {
    Rc::new(RefCell::new(String::new()))
}

pub trait PostHandler {
    /// Receive one post.
    fn post(&mut self, p: RP) -> Out<()>;
    /// All posts have been delivered; emit anything held back, then flush the next handler.
    fn flush(&mut self) -> Out<()> {
        Ok(())
    }
    /// Reset held-back state (used by interval/subtotal between groups).
    fn clear(&mut self) {}
}

pub type Handler<'a> = Box<dyn PostHandler + 'a>;

/// Terminal handler: collects posts into a vector.
pub struct Collect {
    pub posts: Rc<RefCell<Vec<RP>>>,
}

impl PostHandler for Collect {
    fn post(&mut self, p: RP) -> Out<()> {
        self.posts.borrow_mut().push(p);
        Ok(())
    }
}

/// Push every post of `posts` through `h`, then flush it.
pub fn feed(h: &mut dyn PostHandler, posts: Vec<RP>) -> Out<()> {
    for p in posts {
        h.post(p)?;
    }
    h.flush()
}
