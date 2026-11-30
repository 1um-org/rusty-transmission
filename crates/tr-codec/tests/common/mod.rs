/// Returns the embedded upstream fixture at the given relative path.
pub fn fixture(rel: &str) -> Result<&'static [u8], String> {
    let bytes: &'static [u8] = match rel {
        "api-compat/legacy_resume.benc" => {
            include_bytes!("../fixtures/api-compat/legacy_resume.benc")
        }
        "api-compat/modern_resume.benc" => {
            include_bytes!("../fixtures/api-compat/modern_resume.benc")
        }
        "libtransmission/Android-x86 8.1 r6 iso.torrent" => {
            include_bytes!("../fixtures/libtransmission/Android-x86 8.1 r6 iso.torrent")
        }
        "libtransmission/alice_in_wonderland_librivox_archive.torrent" => include_bytes!(
            "../fixtures/libtransmission/alice_in_wonderland_librivox_archive.torrent"
        ),
        "libtransmission/archlinux-2025.05.01-x86_64.iso.magnet" => {
            include_bytes!("../fixtures/libtransmission/archlinux-2025.05.01-x86_64.iso.magnet")
        }
        "libtransmission/archlinux-2025.05.01-x86_64.iso.torrent" => {
            include_bytes!("../fixtures/libtransmission/archlinux-2025.05.01-x86_64.iso.torrent")
        }
        "libtransmission/bad-pieces-key.torrent" => {
            include_bytes!("../fixtures/libtransmission/bad-pieces-key.torrent")
        }
        "libtransmission/bad-utf8-path.torrent" => {
            include_bytes!("../fixtures/libtransmission/bad-utf8-path.torrent")
        }
        "libtransmission/debian-11.2.0-amd64-DVD-1.iso.torrent" => {
            include_bytes!("../fixtures/libtransmission/debian-11.2.0-amd64-DVD-1.iso.torrent")
        }
        "libtransmission/debian-11.2.0-amd64-DVD-1.iso.torrent.added" => include_bytes!(
            "../fixtures/libtransmission/debian-11.2.0-amd64-DVD-1.iso.torrent.added"
        ),
        "libtransmission/dup-files.torrent" => {
            include_bytes!("../fixtures/libtransmission/dup-files.torrent")
        }
        "libtransmission/dup-pieces-key.torrent" => {
            include_bytes!("../fixtures/libtransmission/dup-pieces-key.torrent")
        }
        "libtransmission/empty-pieces-key.torrent" => {
            include_bytes!("../fixtures/libtransmission/empty-pieces-key.torrent")
        }
        "libtransmission/gimp-2.10.32-1-arm64.dmg.torrent" => {
            include_bytes!("../fixtures/libtransmission/gimp-2.10.32-1-arm64.dmg.torrent")
        }
        "libtransmission/invalid-pieces-length.torrent" => {
            include_bytes!("../fixtures/libtransmission/invalid-pieces-length.torrent")
        }
        "libtransmission/missing-pieces-key.torrent" => {
            include_bytes!("../fixtures/libtransmission/missing-pieces-key.torrent")
        }
        "libtransmission/perfect-pieces.torrent" => {
            include_bytes!("../fixtures/libtransmission/perfect-pieces.torrent")
        }
        "libtransmission/too-few-pieces.torrent" => {
            include_bytes!("../fixtures/libtransmission/too-few-pieces.torrent")
        }
        "libtransmission/too-many-pieces.torrent" => {
            include_bytes!("../fixtures/libtransmission/too-many-pieces.torrent")
        }
        "libtransmission/ubuntu-18.04.6-desktop-amd64.iso.torrent" => {
            include_bytes!("../fixtures/libtransmission/ubuntu-18.04.6-desktop-amd64.iso.torrent")
        }
        "libtransmission/ubuntu-20.04.4-desktop-amd64.iso.torrent" => {
            include_bytes!("../fixtures/libtransmission/ubuntu-20.04.4-desktop-amd64.iso.torrent")
        }
        "libtransmission/user-dirs.dirs" => {
            include_bytes!("../fixtures/libtransmission/user-dirs.dirs")
        }
        "libtransmission/webseed-getright-list.torrent" => {
            include_bytes!("../fixtures/libtransmission/webseed-getright-list.torrent")
        }
        "libtransmission/webseed-getright-string.torrent" => {
            include_bytes!("../fixtures/libtransmission/webseed-getright-string.torrent")
        }
        "utils/Inner_Sanctum_movie_archive.show" => {
            include_bytes!("../fixtures/utils/Inner_Sanctum_movie_archive.show")
        }
        "utils/Inner_Sanctum_movie_archive.torrent" => {
            include_bytes!("../fixtures/utils/Inner_Sanctum_movie_archive.torrent")
        }
        "utils/Thor_and_the_Amazon_Women.avi.show" => {
            include_bytes!("../fixtures/utils/Thor_and_the_Amazon_Women.avi.show")
        }
        "utils/Thor_and_the_Amazon_Women.avi.torrent" => {
            include_bytes!("../fixtures/utils/Thor_and_the_Amazon_Women.avi.torrent")
        }
        "utils/bitcomet.utf-8.special.show" => {
            include_bytes!("../fixtures/utils/bitcomet.utf-8.special.show")
        }
        "utils/bitcomet.utf-8.special.torrent" => {
            include_bytes!("../fixtures/utils/bitcomet.utf-8.special.torrent")
        }
        "utils/bittorrent-v2-hybrid-test.show" => {
            include_bytes!("../fixtures/utils/bittorrent-v2-hybrid-test.show")
        }
        "utils/bittorrent-v2-hybrid-test.torrent" => {
            include_bytes!("../fixtures/utils/bittorrent-v2-hybrid-test.torrent")
        }
        "utils/bittorrent-v2-test.show" => {
            include_bytes!("../fixtures/utils/bittorrent-v2-test.show")
        }
        "utils/bittorrent-v2-test.torrent" => {
            include_bytes!("../fixtures/utils/bittorrent-v2-test.torrent")
        }
        "utils/hybrid-single-ubuntu-20.04.3-desktop-amd64.iso.show" => {
            include_bytes!("../fixtures/utils/hybrid-single-ubuntu-20.04.3-desktop-amd64.iso.show")
        }
        "utils/hybrid-single-ubuntu-20.04.3-desktop-amd64.iso.torrent" => include_bytes!(
            "../fixtures/utils/hybrid-single-ubuntu-20.04.3-desktop-amd64.iso.torrent"
        ),
        "utils/ubuntu-20.04.3-desktop-amd64.iso.show" => {
            include_bytes!("../fixtures/utils/ubuntu-20.04.3-desktop-amd64.iso.show")
        }
        "utils/ubuntu-20.04.3-desktop-amd64.iso.torrent" => {
            include_bytes!("../fixtures/utils/ubuntu-20.04.3-desktop-amd64.iso.torrent")
        }
        _ => return Err(format!("unknown fixture {rel}")),
    };
    Ok(bytes)
}
