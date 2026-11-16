// Phase 4 regression tests (not translated from upstream; no line format, no ledger row).
// U9c: tests for fixes made in Phase 4 whose natural test file has no upstream counterpart.
use crate::bandwidth::*;
use crate::transmission::*;
use crate::utils::*;
use crate::values::*;
use crate::*;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

/// Raw pointer to a `tr_bandwidth` handed to another thread, as the daemon's periodic_update thread
/// reaches the session's top bandwidth object through `tr_session*` (upstream shares it unlocked).
struct SharedBandwidth(*mut tr_bandwidth);
// SAFETY: this mirrors upstream, where the session's top bandwidth is read from the daemon main thread
// while the session thread runs on it; the object outlives both threads (joined before drop).
unsafe impl Send for SharedBandwidth {}

// F-U5-1 (docs/phase4/U5b-fixes.md section 2, DEV bandwidth.006): `band_` was a RefCell, so the daemon
// main thread's `get_raw_speed` (which writes the rate cache) overlapping the session thread's
// `clamp` / `notify_bandwidth_consumed` / `allocate` panicked with "already (mutably) borrowed".
// One thread reads the speeds the way `tr_daemon::report_status` does while the other runs the
// session-thread operations on the same object for 2 seconds; neither may panic.
TEST!(Phase4Regress, bandwidth_cross_thread_raw_speed_read_does_not_panic, {
    let mut root = tr_bandwidth::new(None, false);
    let mut child = tr_bandwidth::new(Some(&mut *root), false);
    let mut leaf = tr_bandwidth::new(Some(&mut *child), false);
    for dir in [TR_UP, TR_DOWN] {
        let limit = tr_bandwidth__Speed::new__2(100, SpeedUnits::KByps);
        for b in [&mut *root, &mut *child, &mut *leaf] {
            b.set_desired_speed(dir, limit);
            b.set_limited(dir, true);
        }
    }

    let stop = Arc::new(AtomicBool::new(false));
    let reads = Arc::new(AtomicU64::new(0));
    let top = SharedBandwidth(&mut *root as *mut tr_bandwidth);
    let reader = {
        let stop = Arc::clone(&stop);
        let reads = Arc::clone(&reads);
        std::thread::spawn(move || {
            let top = top;
            while !stop.load(Ordering::Relaxed) {
                // SAFETY: the object outlives this thread (joined below before the objects drop).
                let b = unsafe { &*top.0 };
                let now = tr_time_msec();
                for dir in [TR_UP, TR_DOWN] {
                    let _ = b.get_raw_speed(now, dir);
                    let _ = b.get_piece_speed(now, dir);
                }
                reads.fetch_add(1, Ordering::Relaxed);
            }
        })
    };

    let root_ptr: *mut tr_bandwidth = &mut *root;
    let leaf_ptr: *mut tr_bandwidth = &mut *leaf;
    let start = std::time::Instant::now();
    let mut n = 0usize;
    while start.elapsed() < std::time::Duration::from_secs(2) {
        for dir in [TR_UP, TR_DOWN] {
            // SAFETY: both objects are alive until after the reader is joined.
            let (r, l) = unsafe { (&mut *root_ptr, &mut *leaf_ptr) };
            let clamped = l.clamp(dir, 16384);
            EXPECT_LE!(clamped, 16384usize);
            l.notify_bandwidth_consumed(dir, 1000 + (n % 5000), n % 2 == 0, tr_time_msec());
            r.allocate(500);
        }
        n += 1;
    }

    stop.store(true, Ordering::Relaxed);
    let joined = reader.join();
    EXPECT_TRUE!(joined.is_ok(); "the reader thread panicked (RefCell borrow conflict?)");
    EXPECT_GT!(n, 0usize);
    EXPECT_GT!(reads.load(Ordering::Relaxed), 0u64);
    drop(leaf);
    drop(child);
    drop(root);
});

// Phase 4 regression, F-U10c-1 (docs/phase4/U10d-wide.md section 5): `shim::wide` division (Knuth Algorithm D,
// `rem_in_place`) and `powm`. Not translated from upstream: no line format, no ledger row.
//
// Reference values are computed by Python (`pow`, `divmod`) over the same operands, never by the shim. The shim's
// helpers (`rem_in_place`, `mul_into`) are private, so the division checks go through `powm`: `powm(a, 1, m)` is
// `a mod m` and `powm(a, 2, m)` is `a^2 mod m`. The division identity `a == q*m + r` and `r < m` are checked with a
// test-side oracle (bit-serial division and schoolbook mul/add on `Vec<u64>`), not with the shim's own mul/add.
mod wide_regress {
    use crate::shim::wide::{powm, UintWide};
    use std::cmp::Ordering;
    
    /// MSE prime (`peer_mse.rs`, upstream `peer-mse.cc` `Prime`).
    const MSE_PRIME_HEX: &str = "0xFFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F14374FE1356D6D51C245E485B576625E7EC6F44C42E9A63A36210000000000090563";

    /// Number of random pairs per width in the property test (fixed seed, so the run is repeatable).
    const PROPERTY_CASES: usize = 2000;

    const KA_768_160: &[(&str, &str, &str, &str)] = &[
        ("2", "678f1f9da2ac77fd36c68c2af238f89b35daa570", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "1940dbe67979c6cfcd7f6c7bb89edfe4d831ca4d91ddd89d927fe773b09e04f9885c02dae4ac95865b255cf99e5025385d36a4f35b553d7f9543f9c8bd3ad968206674da0b757dd4003e14d09667294fdacd868de74fce6a18b9e84313d48b7e"),
        ("0", "5", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "0"),
        ("0", "0", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "1"),
        ("5", "0", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "1"),
        ("ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090562", "8000000000000000000000000000000000000000", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "1"),
        ("ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090562", "8000000000000000000000000000000000000001", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090562"),
        ("ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "7", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "0"),
        ("ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090564", "a5a7d0e28115dd9a565b8fb4ee302ee3db5be285", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "1"),
        ("ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090562", "1", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090562"),
        ("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "ffffffffffffffffffffffffffffffffffffffff", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "94ac2e467a831931b23abe2f13dbb8055ffa1f513758f457546d275e90caeae4cf07358ea7dcfe3efe3a504627aad77aa09860721335890554e33fbf530395fb54ad738679b467f4b10f26ecc006cf182bbc2692f2cc6395bcf2617cf079cac9"),
        ("800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000", "30575f9581849382035e26fb931f33f5525bb613", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "a6917de24f81a05bc23446e972723a30c454cae1d2b71b1b572c9fa9e817f320cf0361ef29652d99347de02d67d8531998831030c9abff013bbaef75cc8196c56804b5773c2db76276d684616bc986c174e572e32ce40b0af6cec47d65955283"),
        ("396355ef095fea42b4dd37aadfdaba17d51862a641dec90c8ec32bcf5b584c948fb4b6476fe6879085600dbf904023d83eb65079f06245c68095682e5d343b47fdd0b802930beadda0ce37d98080af8d857a05c4c296ab1301adfa28b006c93f", "1", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "396355ef095fea42b4dd37aadfdaba17d51862a641dec90c8ec32bcf5b584c948fb4b6476fe6879085600dbf904023d83eb65079f06245c68095682e5d343b47fdd0b802930beadda0ce37d98080af8d857a05c4c296ab1301adfa28b006c93f"),
        ("396355ef095fea42b4dd37aadfdaba17d51862a641dec90c8ec32bcf5b584c948fb4b6476fe6879085600dbf904023d83eb65079f06245c68095682e5d343b47fdd0b802930beadda0ce37d98080af8d857a05c4c296ab1301adfa28b006c93f", "2", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "6361103c2630b51f3685e655a302538bc308f0e9a7d5e353b19da5885c83134678bfda37ea3b47c459793bb803e557b797dc93f59de79c34f1028618ee75b2ea2745da4b445080491acb0227b41cd6c1046cc718cf35125f32f6b13cbec8fd20"),
        ("b99138c2314a340a28638282b67689b67c60865c65419878368a6ae5f089a5d301b22b44017b200f94489bbdd107033f3a5354062f1913543470ddb2e5e8f6be7753d041c80b16d31f61397ea49b9696751e540267333ad46f48a5a092a25d95", "8c4d3df5889f834cba1c22f23fd7cb1b236c9b37", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "bc17c5a35f44516f508fcd551d59ddb66e75183208c30ac374e5f0c7016dd54a155d5a608c446d849c0315e4092a2bc1ab4cb387c53d4171d8ed5186e31206cbecdafac9ab813007037f865092af52354706aeecfa84d662942f025e7d9f35d6"),
        ("6c5acf4ca048b6404a59d6d1511153b19fa2baa7a0e41bb82ff7443feb3e81181ea1d7b7d146e18a6ae1af8100dd369ea0c535757f3ddff235a7bfa87349251034349d2d14c6414b9771a7bd2a7c71801d7e7a5b648d4236c6048f5f3c82433a", "c2a73162638dcaaf63a6d0d23e7b00e0d60b43d6", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "bb33f5764fe0d18f70b5cf82a30bfb1829601cbcdecafe06e61bef8517b7f133a212edaf15a44e12825112dc4e79005aaa855b5c592519de464c6ad8c7e041049cf96ffc5db2b217561490c49a27376a7a0638577ea6aa19ef7b7d35ba1c2947"),
        ("be2fc5d56743709e11de07a902fd4d580f546e2bfc9c803afefb7db03c836e8bee80e36b7d42abcb3b36bb7586103de59f556435f8aa9567bc63f47d66bc8c2262ab60504d9c12f31d488a4da2ece740e455feea8d5dfa7c76d46c611f07d096", "9a7ac9650637ee322fe5389907e9bcb23b03d559", "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "f3bc400ab8afdfcfd60a3d93945b1578806a365d91e303ec54769ea78c70e56960cc0ccc16030d92d26c077256d5234478b087317020adb3ff781339a7dec46fd938a50e9dc8c6795872a1bcecae266dfb17b795f9423fd526ed8d7f8e2d18f9"),
        ("1fd60dbef5afc025dfe1667eb4cddf11b90ec13a6e70491760393fb14d9a889895fc136d6584022ca87ddcc90e5cbfd29336c183b2068817a2b254295d3944b8348f421bbbd18e52f0723aeeb2db70c05205b3ce505e8b2c3dbdf772f8abcdd8", "1dcc8274e59fefd983ea695ad4aa496025aa811", "800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001", "5e0a9990ac226c55ddefb61157781f489a601f6280ba6ee75b80aa73d88fb9ff57715f17be55ca77ecb627c139405b89a3305662e39e53ddfc0a937edd997816dfc48f9b12aff2d6498974031513ae2c2d6bd0c9bbffd08f83934c51c737a749"),
        ("a72a09f46b153c08dd072e3796f85e281b0e0acc00a8fa538f577ed76c72567f95d9c5b49a54d7d9144d76cf6225d3d780a4ed48bdf093c4a614a1811cf7f09b84b679c2eac7ffbe12b9bb9b0a109f80fa21b9ebf525ea67eb6d6f808d79d3b3", "a2cc07d478a5c415faad0ad8befad35fb0a85173", "100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000009", "4cd1f5599f9c8a87d117cd0317327967efba17cb78c2798389cb0ae28b7154b520e29251ad78374dc4fc3a4816b905da11ad39f6f030e01c107c7b77e9a113641969998ccb340964ecb5021bdf858b51f1cf0de4c0301ee0"),
        ("e1cff5deb1c06d5a19286a3ad83c2b3ee1809d5df837932c34124e290930ef719d15657d4439be45bf5f9cc55f603e14ed36eec60c0b0282a36993aa5937d36511b28378a9784d2d518c0fb3f4d9e434c03c903ab25efbdf83f0ab653e3d902a", "ea559e935b543baaaaecf3603980e797779ee471", "ffffffffffffffffefffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "262144ae2691adcd56f7a0934657de7e83a09688d68e4e241d523740e77d71a168db1b6aa942e59490fb746ec328b40fae649b5f3bb63ad5a33e8ab30fc98184015919f1a02b45d764baaf39a70e2e5d07a67af30b0c838a8e1dddfc35068d1c"),
        ("e7b13cae1b7210e9731b29c15b5a42cba82be1be80c3315ae5ef97674568fc41680b0a63859c8df7b0b861a115eec3f990081b4840db1fbbb7f6e22d3e2c4be1b06c3d03eea7a8e17dcc4c5133cf6001818b96f6f38e09e90be082cc2395e282", "9bc65b96106acbd1583a38e37e4cf4865caac84f", "ffffffffffffffffefffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", "c99f7fbd24d2f79b714c90793cad2497d5bb49cc17a2d53a68885271841e4381f2ad1f052c5ee2876579d881f90d940c7e829f449c12379ecb91b0f8f8bfaaba8eba093c74a4d90a330a656356b77144dbd9089566d8bfcdd81994daa29906ac"),
        ("a3c4548c63d87db6834377ae71f2ee3c0ec6a7694a83c800c317783a26c9169807acd2300eb1244bdffdc46a4cad6d22beae205328119a8ba29b55d2dc6f7a9ba07cdd529c89678ce135266b01e35d48f1eb0fefe8b49dacf893dbbc555900e2", "b37f18cdba2b9f138df12cd80e44d9041a7e584d", "ffffffffffffffc5", "942bd2a5fd8df37f"),
        ("a69298b523ef1883e9eebbf74b26ba326501384a7e541a9bb9709503c04b6ab5c84a4cc55a80c4bd38f4fb7eff77918b2b574f4695989ff9aaa567b1e8d8348f693b7290253ac4d23dbc55d8399638d4b8cb545754af3aef639c45506089bfea", "3cc292f65183d617f43457f35a29793abf533598", "f4243", "9b2d7"),
        ("4cbe548d2969e887018a4d0eec21f70138dca3e3cd36d699ea35c1c506fc584388e4f8f4ac2893563bc378816c9e206604c06b9c5dd02657f6ad151d4be02a6239f6d3c348b09dccb0f31b3e88a0bf595b1e1a9c7135fecc0e64f25830aaeb9d", "fc6ffa7bf9ab788067d5771fd4c715f9eff57c5", "7fffffffffffffffffffffffffffffff", "280074e33a8b200c6d88286ec1f1a119"),
        ("e9c5bf8fdaa4844b76c28252ff1c93bc69b08b1c7b5805a639e178132a598e28d7e56029f82f8a914a699938c12e8efb224a365af1e5ff06f85e404a1c4aed7d4e45b20690f80c3986a0b628320a3c8657c5be2573dbece16aabbd05457ed5ba", "f0731e27f908317acdd9a4e4a92151310ff0ac83", "20000000000000003", "1d9ff39ba8d5b7f84"),
        ("cfaa3a975ec76173de35c76f108ac936591188002753a5d765b90fe7bfa8a5fd6bc813307940e02ccb8935354f2fdaedec76a9af6762c009212105e96dc096da953c5e19d75bede645e5d51908fb37baea0eb059fb1006d70f06d61a431d3d62", "b7fd44b42e75e47ca2cd549d986b94bd22a131", "100000000000000000000000000000000000000000000000000", "0"),
        ("439983f0a9dc68b58c2bf7364df92bf7521683e0d64f536df94d33a98307f97e301d49c9192661e0b1e5819a37bf3382981373be3594660fac052ea41b0a469002e02a928fa9e90dbd6bea42650d181f6832017ca3a9b791f999d7217a46bad8", "66a73fcab15b4ad75f4a1e14ab8f395955759c60", "10000000000000000", "0"),
        ("8817d37c5a91582562a9a16be8a5375b7d38f4eb53c2627842d1f55dde87a57e4d8a613d2da6f01658b5d858303eee60ada0bddfae499a3a9e8f1ff3f0a143ce0ef66f6417ca0a66afe86b3a66285c86fae64ae65f073cebecc1e1b21adebca9", "0", "1", "0"),
        ("44cafc846a2419db6af24548fc01ab9846fef5c060ebe941e9e25da9eb885793d7fbfe0e4482a5cc0d190d67146d2c826430e80224ef666ffb4ba12704f751c9e2f68da4bf967efc7bd0991385e0600a61f3514fcff303d70b71d37c9beaa1f2", "5", "1", "0"),
        ("3039", "41b435d660de8d78357fad67e3f56f188972c9c1", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "7427660a128ac5e3ba3981f26de91d248d4938e4f1b06ceefc8936c146405a125bfcd202fe802770dfa3340fe87f20d2c038fb6901a9ae68581fe3aeac7a9ebcfa4053f410869aa2dc9c788a6f5b1beb8054537a585c833acd6c5ed88094c9bc"),
        ("800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001", "6a4508557d2e4113eaba0ee0bf9f008cded73395", "800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000001", "0"),
        ("c6b62e0c2c59f8f9daf64b4f0705025912592e2f87559f780added464bc5dfc12b1c82e20d029cef51f4b8b7b1e035e71cade88a76d5511983081321a72da858191578e07aaad902bc6b01317c7f5ce49ef6a7d840150039289b3627337b0f3a", "5e156dcc261ff4e9e9e9fa4c600202c746962e6b", "ffffffffffffffffc90fdaa22168c234c4c6628b80dc1cd129024e088a67cc74020bbea63b139b22514a08798e3404ddef9519b3cd3a431b302b0a6df25f14374fe1356d6d51c245e485b576625e7ec6f44c42e9a63a36210000000000090563", "c73a56acf1ad163e3d7028b8e168edae8b96c4446bf3a2ebdca9bb211169a32c5debdc4b8cbd9769ab82bb535f97aa8d4948a4dc92f0b96e1d1644aa49c136dc9595a8f8a6dd3c3562267abb44c0d0a8c33c826fa466443f5dbbf10e315490f"),
    ];
    const KA_160_160: &[(&str, &str, &str, &str)] = &[
        ("4930560af0f193aa9c6c34417dd99bf6c8de31dd", "88da6a5dd37f84074d96cd3e11ede8010bb476b6", "ffffffffffffffffffffffffffffffffffffffff", "9d6b029a54813a267792e04ce87bc4cf48b1b6ad"),
        ("715d5382f9aa77317e4ae6ebd666e882671eaf7", "10ae5fecae1ed13da97b1636867577c8af182a1c", "8000000000000000000000000000000000000001", "28fb1e375075672e8fd5b158d9ee351dfd129771"),
        ("4d60759d0df1087ca80a09cb07b65bb989b42fd4", "277fa17762781ab36ec0d02cc86e209b3649c863", "100000000000000000000000000000001", "cbdacdf1269fe718c86ef536f9695e5d"),
        ("694a7c5ff6bf7e542e32a0e0d0237576a310f576", "5b2d1b7508bb6b7daa8a4a74379c4a8e0a153921", "3b9aca07", "34117d91"),
        ("c5467892d483edf861a32905d253f0afe1f914f3", "c4f7edf1cd6ee1f41fc5384cded0bea70e245f0c", "7fffffffffffffffffffffffffffffff", "2ae284b3a4c1c1c32b07cee6b063f5ef"),
        ("d41b5b85e210d1e9621289a375a03b365ff5526e", "18547b6d2ec71c83e4d2cf2c18622ccea241f876", "ffffffffffffffffffffffffffffffffffffffd1", "ae8a2db2049e7c402681571955eb30e153ed0e0"),
        ("4b96dbab1e57456264d3d3b7741c34e8cb358cea", "1", "ffffffffffffffffffffffffffffffffffffffd1", "4b96dbab1e57456264d3d3b7741c34e8cb358cea"),
        ("95e1e367ff16a13678d607a19a00c10fc44d380", "2", "ffffffffffffffffffffffffffffffffffffffd1", "86398c7ca9b9de9dc8df00b93bf33f81e0fa0b4e"),
        ("8000000000000000000000000000000000000007", "6082b2e1abfbb348b940d1185be03339a865cbcc", "8000000000000000000000000000000000000001", "2383d52fb60512a86b7d3b42ad8065fdba008308"),
    ];
    const KA_256_768: &[(&str, &str, &str, &str)] = &[
        ("d7b85f572ddc1f5934bae48b163d419bde81a3ef9dc1039b132c0f049fd3311b", "2e17c009a87d1574bd4024ddc0fbed57d1e583675efe426ff058ce679ffd96fedabafc8d42988d45e72789543e16676be971b5a597f0627c836a76320aca04e4e3d0b3991b76ea268afb0b4384cae9b154875ff2aeaa055b096da582212b7dd", "e10a1065fb2eeb935c96f79e96e5980520caa759ad66afa8cbd84bbfaf1e5937", "bcc71bef5e3db060a8aa07dc7139a9672658ade2b5db080ecf23e28f0c956481"),
        ("5b2b92342632f0e5a90b7a64a5e6261a7cc1135dab7d96e04aed1b9362e09bce", "60364d735da9cb8c7328dd03a7a99e79a31dc89ff1ab24279bdc3ed5ee73c620be127fc88cde0aaabb33f097b18b9a40e81260d2985e65e42b921187a5bad6fe4f2581e7d1d13bc622077b1dfbc022de54c3f6c0ba6797d98ce7106522299985", "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff43", "fdcaa108b6100351538a5ce33a659edef67a34f528275a7076c6280abded8ee2"),
        ("539569232b2b018b151f8b9e095ea94163545e618e51b8f9f1724c09ebee25c6", "c5999828f2066f7dc77e8f6c9bed9204342bea836b6a21470490074768b0690a09c60fe8fb2211e60e9103019693af3cc3c5a3507bd0497ca7b6cd7fa3cc6a525e950cc63abc62e28e676d528ae698c23c8c99b0f046ddfb43c60a208fe54f16", "1000000000000000000000000000000000000000000000001", "a76a5610bdd5f1c65d7258a720efade91e0145670eaa7d9f"),
        ("700c626df9eb5af4f92371273959dadfd2cdb25263c9770fc3f8680b1630b4a9", "800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000", "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff43", "8a20fc8a6443dd99520d658011351037ba175024c551ab7a96f7e49c0df16db8"),
    ];
    const ADDBACK: &[(usize, &str, &str, &str, &str)] = &[
        (768, "8000000000000000ffffffffffffffffffffffffffffffff00000000000000003a499c9bdea7008d6688935a03d0c02cbee970a1187ae6dc25e5ceaa2490ecb97fffffffffffffffba420539c762dcc00000000000000002c90b63f4b8d5de93", "800000000000000180000000000000018000000000000001", "42bd6b1a5e3a2adba9c1608581945487f925ec8e3b0305fd", "2a0a93c95af9682d5d07413496e1514523fc2cd17849d487"),
        (768, "ffffffffffffffffffffffffffffffff4ec7a5bc9e7b088180000000000000010746e016fd5b7b4b0000000000000001fffffffffffffffefffffffffffffffea3932f7c6a3bc160800000000000000180000000000000002804635299eaa358", "80000000000000010000000000000001fffffffffffffffe", "76f0e0cdda9023336321d89f8fe4a1225415fe2a29ef4596", "15bdcf5da8be5ce9eae93f56c9a7080c1aa379c671db5310"),
        (768, "80000000000000008000000000000000000000000000000200000000000000028000000000000000b93dad32e11cabe8000000000000000118ee16e5e3ab25670000000000000003ffffffffffffffffffffffffffffffffffffffffffffffff", "ffffffffffffffff0000000000000002a1b68d3583ae5e52e993ec8330c8fed4", "113fb504e85905b3ab571ff786a4ae36481d69763adbc063f95561d5b63811bb", "ccd766e6915f3dbb0a109b110dc58387437844e0ae463e0cc93b800e05e4af1d"),
        (768, "ffffffffffffffff000000000000000000000000000000030000000000000002efb69152a6f6accb5228842bb44c86e9ffffffffffffffff80000000000000018000000000000001c574a24fedf0dec70000000000000001", "ffffffffffffffff0000000000000000946b6cc0502c92b0592802ae940f680b", "3f1427186a5dee7c13b27c7f44dbd633510ffefd046a3b3311655ec54cfb251e", "bd576d5b261fb5d050b5bd93edaa178febb9345e44802608919e961e64c38679"),
        (768, "800000000000000080000000000000001b067c73f24a837b8000000000000001800000000000000091564f51df141958bb41ea0a7fb56dfa196b0fa8c971babdffffffffffffffff000000000000000000000000000000027fffffffffffffff", "800000000000000100000000000000018273799dba77eb0380000000000000018000000000000001", "3720ab6f4d35e5208a42bc4d3162ced049cbc546a993ce7e1edabca8bab6ce88133ffb1ed88b3a0e", "5a3488e9c2379d23dbc1463756def0fbf01a45c44d41911292d79b90202cea1e5fade7ef26127b9d"),
        (768, "7ffffffffffffffffffffffffffffffeffffffffffffffffffbdf6a56a1842690cfc1e441f4c653cffffffffffffffffc998738138d617e00000000000000001000000000000000141e08e3c7aaddf90", "1000000000000000200000000000000030f233f4e92766c4e7fffffffffffffff", "3768be6df22a71fc8d9acf7394e3c72253b9a5ef10b53a032104b7e92d52e31c", "de5e213f5cec3cab9b7032f25917b9048517c7d72cf330c12a9dd78283f54636"),
        (160, "300000000000000010000000000000000", "300000000000000010000000000000001", "300000000000000010000000000000000", "1"),
    ];

    /// xorshift64* with a fixed seed.
    struct Rng(u64);

    impl Rng {
        fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }

        /// A limb, biased towards the Knuth corner values (0, 1, 2^63 +- 1, 2^63, 2^64 - 1, 2^64 - 2).
        fn limb(&mut self) -> u64 {
            const SPECIAL: [u64; 8] = [0, 1, 2, 1 << 63, (1 << 63) - 1, (1 << 63) + 1, u64::MAX, u64::MAX - 1];
            if self.next_u64() % 10 < 6 {
                SPECIAL[(self.next_u64() % SPECIAL.len() as u64) as usize]
            } else {
                self.next_u64()
            }
        }

        /// A random value of at most `nbits` bits (trimmed).
        fn bits(&mut self, nbits: usize) -> Vec<u64> {
            let mut v: Vec<u64> = (0..nbits.div_ceil(64)).map(|_| self.limb()).collect();
            if nbits % 64 != 0 {
                let last = v.len() - 1;
                v[last] &= (1u64 << (nbits % 64)) - 1;
            }
            trim(v)
        }

        /// A random value of exactly `nbits` bits (top bit set).
        fn exact_bits(&mut self, nbits: usize) -> Vec<u64> {
            let mut v = self.bits(nbits);
            v.resize(nbits.div_ceil(64), 0);
            let top = nbits - 1;
            v[top / 64] |= 1u64 << (top % 64);
            v
        }
    }

    fn trim(mut v: Vec<u64>) -> Vec<u64> {
        while v.last() == Some(&0) {
            v.pop();
        }
        v
    }

    fn limbs_of<const W: usize>(x: &UintWide<W>) -> Vec<u64> {
        let be = x.to_be_bytes();
        let mut out = vec![0u64; W.div_ceil(64)];
        for (i, &byte) in be.iter().rev().enumerate() {
            out[i / 8] |= (byte as u64) << (8 * (i % 8));
        }
        trim(out)
    }

    fn wide_of<const W: usize>(l: &[u64]) -> UintWide<W> {
        let mut be = vec![0u8; W / 8];
        for (i, slot) in be.iter_mut().rev().enumerate() {
            *slot = (l.get(i / 8).copied().unwrap_or(0) >> (8 * (i % 8))) as u8;
        }
        UintWide::from_be_bytes(&be)
    }

    fn cmp_limbs(a: &[u64], b: &[u64]) -> Ordering {
        let (a, b) = (trim(a.to_vec()), trim(b.to_vec()));
        a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
    }

    /// Schoolbook product (oracle).
    fn mul(a: &[u64], b: &[u64]) -> Vec<u64> {
        let mut out = vec![0u64; a.len() + b.len()];
        for (i, &x) in a.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &y) in b.iter().enumerate() {
                let t = (x as u128) * (y as u128) + out[i + j] as u128 + carry;
                out[i + j] = t as u64;
                carry = t >> 64;
            }
            out[i + b.len()] = carry as u64;
        }
        trim(out)
    }

    /// Sum (oracle).
    fn add(a: &[u64], b: &[u64]) -> Vec<u64> {
        let n = a.len().max(b.len());
        let mut out = vec![0u64; n + 1];
        let mut carry = 0u128;
        for i in 0..n {
            let t = a.get(i).copied().unwrap_or(0) as u128 + b.get(i).copied().unwrap_or(0) as u128 + carry;
            out[i] = t as u64;
            carry = t >> 64;
        }
        out[n] = carry as u64;
        trim(out)
    }

    /// `r -= b` for `r >= b` (oracle).
    fn sub_in_place(r: &mut [u64], b: &[u64]) {
        let mut borrow = false;
        for (i, slot) in r.iter_mut().enumerate() {
            let (d1, o1) = slot.overflowing_sub(b.get(i).copied().unwrap_or(0));
            let (d2, o2) = d1.overflowing_sub(borrow as u64);
            *slot = d2;
            borrow = o1 || o2;
        }
        assert!(!borrow, "oracle: subtraction underflow");
    }

    /// `(a / m, a % m)` by bit-serial shift and subtract (oracle; slow but obviously correct).
    fn divrem(a: &[u64], m: &[u64]) -> (Vec<u64>, Vec<u64>) {
        assert!(!trim(m.to_vec()).is_empty(), "oracle: division by zero");
        let mut q = vec![0u64; a.len()];
        let mut r = vec![0u64; m.len() + 1];
        for i in (0..a.len() * 64).rev() {
            let bit = (a[i / 64] >> (i % 64)) & 1;
            let mut carry = bit;
            for limb in r.iter_mut() {
                let next = *limb >> 63;
                *limb = (*limb << 1) | carry;
                carry = next;
            }
            if cmp_limbs(&r, m) != Ordering::Less {
                sub_in_place(&mut r, m);
                q[i / 64] |= 1u64 << (i % 64);
            }
        }
        (trim(q), trim(r))
    }

    /// Checks `a mod m` through `powm` (exponents 1 and 2) and the oracle identity; returns `a mod m`.
    fn check_pair<const W: usize>(a: &[u64], m: &[u64], what: &str) -> Vec<u64> {
        let (q, r) = divrem(a, m);
        assert_eq!(cmp_limbs(&r, m), Ordering::Less, "{what}: remainder not below the divisor");
        assert_eq!(add(&mul(&q, m), &r), trim(a.to_vec()), "{what}: a != q*m + r");
        let base = wide_of::<W>(a);
        let modulus = wide_of::<W>(m);
        assert_eq!(
            limbs_of(&powm(&base, &UintWide::<8>::from_u64(1), &modulus)),
            r,
            "{what}: powm(a, 1, m) != a mod m"
        );
        let sq = divrem(&mul(&r, &r), m).1;
        assert_eq!(
            limbs_of(&powm(&base, &UintWide::<8>::from_u64(2), &modulus)),
            sq,
            "{what}: powm(a, 2, m) != a^2 mod m"
        );
        r
    }

    /// Property test: fixed-seed random pairs at widths 160 and 768 (dividend of `W` bits, divisor of 2..=W bits,
    /// half of the divisors with a biased top limb), checked against the oracle.
    fn property_width<const W: usize>(rng: &mut Rng, cases: usize) {
        for case in 0..cases {
            let a = rng.bits(W);
            let m_bits = 2 + (rng.next_u64() as usize) % (W - 1);
            let m = rng.exact_bits(m_bits);
            check_pair::<W>(&a, &m, &format!("W={W} case {case} m_bits={m_bits}"));
        }
    }

    #[test]
    fn wide_divmod_property_fixed_seed() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        property_width::<160>(&mut rng, PROPERTY_CASES);
        property_width::<768>(&mut rng, PROPERTY_CASES);
    }

    /// Edge pairs at width `W`: zero and one dividends, dividend equal to, one below and one above the divisor,
    /// divisors that are powers of two or single limbs, all-ones dividends, and dividends below the divisor.
    fn edge_pairs<const W: usize>() {
        let hex = |s: &str| limbs_of(&UintWide::<W>::from_hex_str(s));
        let all = "f".repeat(W / 4);
        let all_minus_one = format!("{}e", "f".repeat(W / 4 - 1));
        let half = format!("8{}", "0".repeat(W / 4 - 1));
        let cases: [(String, String); 16] = [
            ("0".into(), "2".into()),
            ("1".into(), "2".into()),
            (all.clone(), "2".into()),
            (all.clone(), all.clone()),
            (all.clone(), all_minus_one.clone()),
            (all_minus_one.clone(), all.clone()),
            (half.clone(), "ffffffffffffffff".into()),
            (half.clone(), "10000000000000000".into()),
            ("10000000000000000".into(), "ffffffffffffffff".into()),
            ("10000000000000000".into(), "fffffffffffffffe".into()),
            (all.clone(), "ffffffffffffffc5".into()),
            (all.clone(), "f423".into()),
            ("1".into(), all.clone()),
            (half.clone(), half.clone()),
            (format!("{}{}", "1", "0".repeat(16 * 2)), "10000000000000001".into()),
            (all.clone(), "10000000000000001".into()),
        ];
        for (i, (a, m)) in cases.iter().enumerate() {
            check_pair::<W>(&hex(a), &hex(m), &format!("W={W} edge {i} a={a} m={m}"));
        }
    }

    #[test]
    fn wide_divmod_edge_pairs() {
        edge_pairs::<160>();
        edge_pairs::<768>();
    }

    /// Known answers computed by Python `pow`: `(base, exponent, modulus, base^exponent mod modulus)`.
    fn known_answers<const B: usize, const E: usize>(table: &[(&str, &str, &str, &str)]) {
        for (i, &(b, e, m, r)) in table.iter().enumerate() {
            let got = powm(
                &UintWide::<B>::from_hex_str(b),
                &UintWide::<E>::from_hex_str(e),
                &UintWide::<B>::from_hex_str(m),
            );
            assert_eq!(got, UintWide::<B>::from_hex_str(r), "row {i}: base {b} exponent {e} modulus {m}");
        }
    }

    #[test]
    fn wide_powm_768_160_known_answers() {
        known_answers::<768, 160>(KA_768_160);
        // exponent 0 gives 1 for a modulus other than 1 (C++ behaviour), with the MSE prime
        let p = UintWide::<768>::from_hex_str(MSE_PRIME_HEX);
        assert_eq!(
            powm(&UintWide::<768>::from_u64(2), &UintWide::<160>::from_u64(0), &p),
            UintWide::<768>::from_u64(1)
        );
    }

    #[test]
    fn wide_powm_160_160_known_answers() {
        known_answers::<160, 160>(KA_160_160);
    }

    #[test]
    fn wide_powm_256_768_known_answers() {
        // exponent wider than the base
        known_answers::<256, 768>(KA_256_768);
    }

    /// Operands for which the Knuth D6 add-back step runs (found by a Python mirror of `rem_in_place`, which
    /// counts the add-back events; expected values from Python). `a` is reduced by `powm(a, 1, m)`, so the
    /// divisor is the modulus and the base is the dividend.
    fn addback<const W: usize>(a: &str, m: &str, r1: &str, r2: &str) {
        let base = UintWide::<W>::from_hex_str(a);
        let modulus = UintWide::<W>::from_hex_str(m);
        assert_eq!(
            powm(&base, &UintWide::<8>::from_u64(1), &modulus),
            UintWide::<W>::from_hex_str(r1),
            "powm(a, 1, m), a={a} m={m}"
        );
        assert_eq!(
            powm(&base, &UintWide::<8>::from_u64(2), &modulus),
            UintWide::<W>::from_hex_str(r2),
            "powm(a, 2, m), a={a} m={m}"
        );
    }

    #[test]
    fn wide_powm_addback_vectors() {
        for &(w, a, m, r1, r2) in ADDBACK {
            match w {
                160 => addback::<160>(a, m, r1, r2),
                768 => addback::<768>(a, m, r1, r2),
                _ => unreachable!("width {w} not in the table"),
            }
        }
    }

    /// Coarse performance guard for F-U10c-1 (the bit-serial reduction took about 4 ms per `powm::<768, 160>`, so
    /// 200 calls took about 0.8 s; the Knuth D reduction takes about 0.17 ms per call). Release only:
    /// `cfg(not(debug_assertions))` compiles this test out of debug builds, which are too slow to time, so it runs
    /// under `cargo test --release` and is skipped in `cargo test`.
    #[cfg(not(debug_assertions))]
    #[test]
    fn wide_powm_768_160_release_speed_guard() {
        use std::time::{Duration, Instant};
        let p = UintWide::<768>::from_hex_str(MSE_PRIME_HEX);
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        let calls: Vec<(UintWide<768>, UintWide<160>)> = (0..200)
            .map(|_| (wide_of::<768>(&rng.bits(768)), wide_of::<160>(&rng.exact_bits(160))))
            .collect();
        let start = Instant::now();
        let mut acc = 0u64;
        for (b, e) in &calls {
            acc ^= powm(b, e, &p).as_u64();
        }
        let elapsed = start.elapsed();
        std::hint::black_box(acc);
        assert!(
            elapsed < Duration::from_millis(500),
            "200 powm::<768, 160> calls took {elapsed:?} (limit 0.5 s)"
        );
    }
}
