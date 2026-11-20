// fixture padding 1
// fixture padding 2
// fixture padding 3
// fixture padding 4
// fixture padding 5
// fixture padding 6
// fixture padding 7
// fixture padding 8
impl<T: ?Sized> Trait for &T {
    fn m(&self) { let _ = Box::new(1); }
}
// fixture padding 12
// fixture padding 13
// fixture padding 14
// fixture padding 15
// fixture padding 16
// fixture padding 17
// fixture padding 18
impl<T> Trait for [T] {
    fn m(&self) { let _ = Box::new(2); }
}
// fixture padding 22
// fixture padding 23
// fixture padding 24
// fixture padding 25
// fixture padding 26
// fixture padding 27
// fixture padding 28
// fixture padding 29
// fixture padding 30
