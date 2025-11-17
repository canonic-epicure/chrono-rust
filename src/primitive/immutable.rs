use std::cell::{Ref, RefCell};
use crate::primitive::reactive::{ReactiveValue, read};

pub trait Threaded<V>
    where
        V: Eq
{
    fn outer(&self) -> &dyn Atom<V>;

    fn prev(&self) -> Option<&dyn Threaded<V>>;

    fn value(&self) -> Ref<V>;
}

pub struct Quark<'a, V> {
    outer: &'a dyn Atom<V>,

    value: RefCell<V>,
}

impl<V: Eq> Threaded<V> for Quark<'_, V> {
    fn outer(&self) -> &dyn Atom<V> {
        todo!()
    }

    fn prev(&self) -> Option<&dyn Threaded<V>> {
        todo!()
    }

    fn value(&self) -> Ref<V> {
        todo!()
    }
}


pub trait Atom<V>: ReactiveValue<V>
    where
        V: Eq
{
    fn current(&self) -> Ref<&dyn Threaded<V>>;

    fn value(&self) -> Ref<V> {
        self.current().value()
    }

    fn set_next(&self, next: &dyn Threaded<V>);
}

