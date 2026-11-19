fn prod_before() { let _ = Box::new(1); }
mod m {
    #![cfg(test)]
    fn t() { let _ = Box::new(2); }
}
fn prod_after() { let _ = Box::new(3); }
