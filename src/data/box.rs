use std::cell::{Ref, RefCell};

use crate::primitive::reactive::{ReactiveContext, ReactiveValue, Writeable};

pub struct ReactiveBox<'a, V> {
    ctx: &'a dyn ReactiveContext,
    value: RefCell<V>,
}

impl<'a, V> ReactiveBox<'a, V> {
    pub fn new(ctx: &'a dyn ReactiveContext, value: V) -> ReactiveBox<'a, V> {
        return ReactiveBox {
            ctx,
            value: RefCell::new(value),
        };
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

