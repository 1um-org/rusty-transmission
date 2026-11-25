//@ upstream: libtransmission/version.h.in
//| #pragma once
// [no-equivalent: include guard]
//|
//| // NOLINTBEGIN
//|
//| #define PEERID_PREFIX             "${TR_PEER_ID_PREFIX}"
pub const PEERID_PREFIX: &[u8] = b"-TR4140-";
//| #define USERAGENT_PREFIX          "${TR_USER_AGENT_PREFIX}"
pub const USERAGENT_PREFIX: &[u8] = b"4.1.4";
//| #define VCS_REVISION              "${TR_VCS_REVISION}"
//| #define VCS_REVISION_NUM          ${TR_VCS_REVISION}
// [dead: Rust item removed, B118 DC-02, D-12402]
// [deviation: version.001] the value is also a #[macro_export] macro (tr_short_version_string) so concat! can build the user agent from it; value unchanged
#[macro_export]
macro_rules! tr_short_version_string {
    () => { "4.1.4" };
}
//| #define SHORT_VERSION_STRING      "${TR_USER_AGENT_PREFIX}"
pub const SHORT_VERSION_STRING: &[u8] = tr_short_version_string!().as_bytes();
//| #define LONG_VERSION_STRING       "${TR_USER_AGENT_PREFIX} (${TR_VCS_REVISION})"
pub const LONG_VERSION_STRING: &[u8] = b"4.1.4 (0)";
//| #define VERSION_STRING_INFOPLIST  ${TR_USER_AGENT_PREFIX}
//| #define BUILD_STRING_INFOPLIST    ${CFBUNDLE_VERSION}
//| #define MAJOR_VERSION             ${TR_VERSION_MAJOR}
//| #define MINOR_VERSION             ${TR_VERSION_MINOR}
//| #define PATCH_VERSION             ${TR_VERSION_PATCH}
// [dead: Rust item removed, B118 DC-02, D-12402]
//|
// TR_BETA_RELEASE, TR_NIGHTLY_RELEASE: #undef in the 4.1.4 reference build (docs/config-macros.md §2.1); no Rust item.
//| #cmakedefine TR_BETA_RELEASE 1
// [no-equivalent: preprocessor directive]
//| #cmakedefine TR_NIGHTLY_RELEASE 1
// [no-equivalent: preprocessor directive]
//| #cmakedefine TR_STABLE_RELEASE 1
// [no-equivalent: preprocessor directive]
//|
//| // NOLINTEND
