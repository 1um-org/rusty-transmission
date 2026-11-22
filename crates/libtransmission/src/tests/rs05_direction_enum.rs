use crate::transmission::*;

#[test]
fn tr_direction_values_and_aliases() {
    assert_eq!(TR_UP as u8, 0);
    assert_eq!(TR_DOWN as u8, 1);
    assert_eq!(TR_CLIENT_TO_PEER, TR_UP);
    assert_eq!(TR_PEER_TO_CLIENT, TR_DOWN);
    assert_eq!(tr_direction::default(), TR_UP);
}
