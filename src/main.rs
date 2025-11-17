use std::rc::Rc;
use chronograph::data::calc::ReactiveCalculation;
use chronograph::data::r#box::ReactiveBox;
use chronograph::primitive::reactive::{ReactiveContext, ReactiveFunction, read, write};

fn run<'a>() {
    let main_context: &MainContext = &MainContext {};

    let box1: Rc<ReactiveBox<i8>> = Rc::new(ReactiveBox::new(main_context, 1i8));

    let box11 = box1.clone();

    let bb: Box<ReactiveFunction<i8>> = Box::new(move |ctx| {
        // 1
        let a = read(ctx, &*box1);
        *a + 1
    });

    let calc1: &ReactiveCalculation<i8> = &ReactiveCalculation::new(main_context, bb);

    println!("{}", read(main_context, calc1));

    write(main_context, &*box11, 2);

    println!("{}", read(main_context, calc1));
}


fn main() {
    run()

    // let main_context: MainContext = MainContext {};
    //
    // let box1 : ReactiveBox<_> = ReactiveBox::new(&main_context, 1i8);
    //
    // let calc1 : ReactiveCalculation<i8> = ReactiveCalculation::new(&main_context, &move |ctx| {
    //     // 1
    //     let a = read(ctx, &box1);
    //
    //     *a + 1
    // });
    //
    // println!("{}", read(&main_context, &calc1));
    // println!("{}", read(&main_context, &calc1));
}

struct MainContext {}

impl ReactiveContext for MainContext {
    fn commit(&self) {
        todo!()
    }

    fn reject(&self) {
        todo!()
    }
}
