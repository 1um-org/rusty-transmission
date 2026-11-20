// fixture padding 1
// fixture padding 2
// fixture padding 3
// fixture padding 4
// fixture padding 5
// fixture padding 6
// fixture padding 7
// fixture padding 8
fn before() {}
#[cfg(test)]
mod t {
    fn x() { let _ = Box::new(1); }
}
fn after() { let _ = Box::new(2); }
// fixture padding 15
// fixture padding 16
// fixture padding 17
// fixture padding 18
// fixture padding 19
// fixture padding 20
