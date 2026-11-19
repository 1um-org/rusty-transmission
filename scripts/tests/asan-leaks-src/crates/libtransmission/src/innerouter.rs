#![allow(dead_code)]
#[cfg(test)]
fn t() { let _ = Box::new(1); }
fn prod_after() { let _ = Box::new(2); }
