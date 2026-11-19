// fixture padding 1
// fixture padding 2
// fixture padding 3
// fixture padding 4
fn prod_a() { let _s = "#[cfg(test)] mod x {"; let _c = '{'; let _d = '}'; let _e = r#"}}"#; let _f = '\''; let _g = '\u{7b}';
/* { /* } */ */
fn prod_b<'a>(x: &'a str) -> &'a str {
    let _ = Box::new(1); // production line after tricky tokens
    x
}
// #[cfg(test)] mod commented {
#[cfg(test)]
mod real_tests {
    fn t() { let _ = "}}}"; let _ = '}'; let _ = Box::new(1); } /* } */
    fn u() { let _ = Box::new(2); } // inside the test mod
}
fn prod_c() { let _ = Box::new(3); } // production after the test mod
// fixture padding 18
// fixture padding 19
// fixture padding 20
