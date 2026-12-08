use tr_codec::rpc_types::METHODS;

use super::dispatch::method_index;

#[test]
fn method_index_matches_methods_array_order() {
    assert_eq!(METHODS.len(), 24);
    for (position, spec) in METHODS.iter().enumerate() {
        assert_eq!(method_index(spec.method), position, "{}", spec.name);
    }
}
