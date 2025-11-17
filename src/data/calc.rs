use std::cell::{Ref, RefCell};

use crate::primitive::reactive::{ReactiveContext, ReactiveFunction, ReactiveValue};

pub struct ReactiveCalculation<'a, V> where V: Eq {
    ctx: &'a dyn ReactiveContext,
    calc: Box<ReactiveFunction<'a, V>>,
    value: RefCell<Option<V>>,
}

impl<'a, V: Eq> ReactiveCalculation<'a, V> {
    pub fn new(ctx: &'a dyn ReactiveContext, calc: Box<ReactiveFunction<'a, V>>) -> ReactiveCalculation<'a, V> {
        return ReactiveCalculation {
            ctx,
            calc,
            value: RefCell::new(None),
        };
    }
}

impl<'a, V: Eq> ReactiveValue<V> for ReactiveCalculation<'a, V> {
    fn context(&self) -> &dyn ReactiveContext {
        self.ctx
    }

    fn read(&self) -> Ref<'_, V> {
        let value_storage = self.value.borrow();

        match *value_storage {
            Some(ref value) => {
                Ref::map(value_storage, |value| {
                    match value {
                        Some(v) => v,
                        None => { panic!() }
                    }
                })
            }
            None => {
                drop(value_storage);

                let mut value_storage = self.value.borrow_mut();
                *value_storage = Some((self.calc)(self.ctx));

                drop(value_storage);

                let value_storage = self.value.borrow();

                Ref::map(value_storage, |value| {
                    match value {
                        Some(v) => v,
                        None => { panic!() }
                    }
                })
            }
        }
    }
}