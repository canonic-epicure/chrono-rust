use std::cell::Ref;

// pub trait Readable<V> {
//     fn read(&self) -> Ref<'_, V>;
// }

pub trait Writeable<V> {
    fn write(&self, value: V);
}

pub trait ReactiveValue<V>
    where
        V: Eq,
{
    fn context(&self) -> &dyn ReactiveContext;

    fn read(&self) -> Ref<V>;
}

pub trait ReactiveContext {
    fn commit(&self);
    fn reject(&self);
}

pub fn read<'a, V, R>(ctx: &dyn ReactiveContext, value: &'a R) -> Ref<'a, V>
    where
        R: ReactiveValue<V>,
        V: Eq,
{
    value.read()
}

pub fn write<V, R>(ctx: &dyn ReactiveContext, reactive_value: &R, value: V)
    where
        R: ReactiveValue<V> + Writeable<V>,
        V: Eq,
{
    reactive_value.write(value)
}

pub type ReactiveFunction<'a, V> = dyn Fn(&'a dyn ReactiveContext) -> V;
