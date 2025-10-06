use std::{hash:: Hash, rc::{Rc, Weak}};
use std::ops::Deref;
use weak_table::WeakHashSet;

pub struct Intern<T>(Rc<T>);

impl<T> PartialEq for Intern<T> {
  fn eq(&self, other: &Intern<T>) -> bool {
    Rc::ptr_eq(&self.0, &other.0)
  }

}

impl<T> Eq for Intern<T> {}

impl<T> Deref for Intern<T> {
  type Target = T;

  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

pub struct HashIntern<T> (WeakHashSet<Weak<T>>);

impl<T: Eq + Hash> HashIntern<T> {

  pub fn new() -> Self {
      HashIntern(WeakHashSet::default())
  }

  pub fn intern(&mut self, value: T) -> Intern<T> {
    if let Some(rc) = self.0.get(&value) {
        Intern(rc)
    } else {
        let rc = Rc::new(value);
        self.0.insert(Rc::clone(&rc));
        Intern(rc)
    }
  }

}

#[test]
fn test_intern_string() {
    let mut intern = HashIntern::new();
    let a = intern.intern("hello".to_string());
    let b = intern.intern("hello".to_string());
    let c = intern.intern("world".to_string());
    assert!(a == b);
    assert!(a != c);
    assert!(Rc::ptr_eq(&a.0, &b.0));
    assert!(!Rc::ptr_eq(&a.0, &c.0));
}

#[test]
fn test_intern_vec() {
    let mut intern = HashIntern::new();
    let a = intern.intern(vec![1, 2, 3]);
    let b = intern.intern(vec![1, 2, 3]);
    let c = intern.intern(vec![4, 5, 6]);
    assert!(a == b);
    assert!(a != c);
    assert!(Rc::ptr_eq(&a.0, &b.0));
    assert!(!Rc::ptr_eq(&a.0, &c.0));
}