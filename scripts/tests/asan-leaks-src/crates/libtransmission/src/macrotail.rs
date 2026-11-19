fn prod_before() { let _ = Box::new(1); }
fn blk() {
    #[cfg(test)]
    println!("x")
}
fn prod_after() { let _ = Box::new(2); }
fn blk2() {
    #[cfg(test)]
    m! { a }
}
fn prod3() { let _ = Box::new(3); }
fn blk3() {
    #[cfg(test)]
    m!(a)
}
fn prod4() { let _ = Box::new(4); }
