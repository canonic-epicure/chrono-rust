use std::cell::{Ref, RefCell};
use std::marker::PhantomData;
use crate::primitive::immutable::{Atom, Quark, Threaded};

use crate::primitive::reactive::{ReactiveContext, ReactiveValue, Writeable};

pub struct ReactiveBox<'a, V> {
    ctx: &'a dyn ReactiveContext,
    current: &'a dyn Threaded<V>,
    _v: PhantomData<V>,
}

impl<'a, V> ReactiveBox<'a, V> {
    pub fn new(ctx: &'a dyn ReactiveContext, value: V) -> ReactiveBox<'a, V> {
        return ReactiveBox {
            ctx,
            current: Quark {
                outer:
                value: RefCell::new(value),
            },
        };
    }
}

impl<V: Eq> Atom<V> for ReactiveBox<'_, V> {
    fn current(&self) -> Ref<&dyn Threaded<V>> {
        todo!()
    }

    fn set_next(&self, next: &dyn Threaded<V>) {
        todo!()
    }
}


impl<'a, V: Eq> ReactiveValue<V> for ReactiveBox<'a, V> {
    fn context(&self) -> &dyn ReactiveContext {
        self.ctx
    }

    fn read(&self) -> Ref<'_, V> {
        self.value.borrow()
    }
}

impl<'a, V> Writeable<V> for ReactiveBox<'a, V> {
    fn write(&self, value: V) {
        let mut a = self.value.borrow_mut();
        *a = value;
    }
}

