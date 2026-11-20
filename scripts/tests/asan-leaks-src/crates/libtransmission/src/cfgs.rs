// fixture padding 1
// fixture padding 2
// fixture padding 3
// fixture padding 4
#[cfg(not(test))]
fn only_prod() { let _ = Box::new(1); }
// fixture padding 7
#[cfg(any(test, feature = "x"))]
fn maybe() { let _ = Box::new(2); }
// fixture padding 10
#[cfg(all(test, target_os = "linux"))]
mod m {
    fn a() { let _ = Box::new(3); }
}
// fixture padding 15
#[test]
fn t() { let _ = Box::new(4); }
// fixture padding 18
struct X;
#[cfg(test)]
impl X {
    fn meth(&self) { let _ = Box::new(5); }
}
// fixture padding 24
fn prod_with_stmt_cfg() {
    #[cfg(test)]
    {
        let _ = Box::new(6);
    }
}
// fixture padding 31
#[cfg(test)]
/// doc between attribute and item
#[derive(Debug)]
struct S { a: u8 }
fn after_s() { let _ = Box::new(7); }
// fixture padding 37
// fixture padding 38
// fixture padding 39
// fixture padding 40
