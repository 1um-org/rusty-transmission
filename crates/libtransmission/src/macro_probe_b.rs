// Defines a #[macro_export] macro the way a translated header module does (R4.22).
#[macro_export]
macro_rules! PROBE_MACRO {
    ($x:expr) => {
        $x * 2
    };
}
