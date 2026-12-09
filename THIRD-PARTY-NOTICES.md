# Third-party notices / 第三方组件声明

This distribution retains Codex's LICENSE and NOTICE. Third-party components
remain under their own licenses. The `licenses/` directory contains the
available original license, copyright and notice files from dependency source
packages used to build the x86_64 and ARM64 executables, including build tools
and procedural macros as a conservative superset of linked components.
`licenses/dependency-inventory.json` records package IDs and declared licenses;
the copied Cargo.toml files preserve each package's metadata and attribution.

When a published crate omitted license files, `upstream-supplement/` contains
texts fetched from its recorded upstream Git commit, with provenance and
hashes. Some published source packages lack both license text and usable VCS
provenance, or their pinned repository also omits that text. For these reviewed
packages this distributor supplies the standard text of the explicitly declared
license, choosing Apache-2.0 when offered as an option, and retaining available
source copyright/license headers, author metadata and declarations. The
debugserver-types package declares MIT and receives the standard MIT grant with
its published author attribution. These are identified as distributor-supplied
materials in each supplement's provenance record, not as upstream files.

Rust standard library copyright and license material is included separately.
For MPL-2.0 components, the exact unmodified source packages used for this build
are included under `licenses/mpl-source/`, with their original licenses. These
files remain available under MPL-2.0, including the right to use, modify and
redistribute them. No additional restrictions are imposed on those sources.
For self_cell this distribution elects its Apache-2.0 option.
Upstream bundled third-party notices are retained under `licenses/upstream/`.
System libraries (glibc, OpenSSL, libgcc, etc.) are dynamically linked and are
not bundled; their packages and notices are provided by the target operating
system. See validation/binary-metadata.json for the actual shared dependencies.

本包保留 Codex 原有许可与声明；第三方组件各自的许可继续适用。
依赖清单包含实际构建涉及的组件及构建工具，不表示这些组件全部静态链接。
下表中的名称和版本对应已归档的依赖源码许可材料。

| Component | Version | Declared license |
| --- | --- | --- |
| nucleo-matcher | 0.3.1 | MPL-2.0 |
| nucleo | 0.5.0 | MPL-2.0 |
| mxc-sdk | 1.1.0 | MIT |
| rmcp-macros | 3.6.0 | Apache-2.0 |
| rmcp | 3.6.0 | Apache-2.0 |
| crossterm | 0.29.0 | MIT |
| tokio-tungstenite | 0.28.0 | MIT |
| tungstenite | 0.27.0 | MIT OR Apache-2.0 |
| sqlx-core | 0.9.0 | MIT OR Apache-2.0 |
| sqlx-sqlite | 0.9.0 | MIT OR Apache-2.0 |
| Inflector | 0.11.4 | BSD-2-Clause |
| addr2line | 0.25.1 | Apache-2.0 OR MIT |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 |
| aead | 0.5.2 | MIT OR Apache-2.0 |
| aes-gcm | 0.10.3 | Apache-2.0 OR MIT |
| aes | 0.8.4 | MIT OR Apache-2.0 |
| aes | 0.9.3 | MIT OR Apache-2.0 |
| age-core | 0.12.0 | MIT OR Apache-2.0 |
| age | 0.12.1 | MIT OR Apache-2.0 |
| ahash | 0.8.12 | MIT OR Apache-2.0 |
| aho-corasick | 1.1.4 | Unlicense OR MIT |
| allocative | 0.3.6 | Apache-2.0 |
| allocative_derive | 0.3.6 | Apache-2.0 |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 |
| ambient-authority | 0.0.2 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| annotate-snippets | 0.9.2 | Apache-2.0/MIT |
| ansi-to-tui | 8.0.1 | MIT |
| anstream | 0.6.21 | MIT OR Apache-2.0 |
| anstyle-parse | 0.2.7 | MIT OR Apache-2.0 |
| anstyle-query | 1.1.5 | MIT OR Apache-2.0 |
| anstyle | 1.0.13 | MIT OR Apache-2.0 |
| anyhow | 1.0.103 | MIT OR Apache-2.0 |
| arboard | 3.6.1 | MIT OR Apache-2.0 |
| arc-swap | 1.9.0 | MIT OR Apache-2.0 |
| arrayref | 0.3.9 | BSD-2-Clause |
| arrayvec | 0.7.6 | MIT OR Apache-2.0 |
| ascii | 1.1.0 | Apache-2.0 OR MIT |
| asn1-rs-derive | 0.6.0 | MIT OR Apache-2.0 |
| asn1-rs-impl | 0.2.0 | MIT/Apache-2.0 |
| asn1-rs | 0.7.1 | MIT OR Apache-2.0 |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 |
| async-channel | 2.5.0 | Apache-2.0 OR MIT |
| async-compression | 0.4.44 | MIT OR Apache-2.0 |
| async-executor | 1.13.3 | Apache-2.0 OR MIT |
| async-fs | 2.2.0 | Apache-2.0 OR MIT |
| async-io | 2.6.0 | Apache-2.0 OR MIT |
| async-lock | 3.4.2 | Apache-2.0 OR MIT |
| async-stream-impl | 0.3.6 | MIT |
| async-stream | 0.3.6 | MIT |
| async-task | 4.7.1 | Apache-2.0 OR MIT |
| async-trait | 0.1.89 | MIT OR Apache-2.0 |
| asynk-strim | 0.1.5 | MIT OR Apache-2.0 |
| atoi | 2.0.0 | MIT |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT |
| atomic | 0.5.3 | Apache-2.0/MIT |
| autocfg | 1.5.1 | Apache-2.0 OR MIT |
| aws-config | 1.8.12 | Apache-2.0 |
| aws-credential-types | 1.2.11 | Apache-2.0 |
| aws-lc-rs | 1.18.1 | ISC AND (Apache-2.0 OR ISC) |
| aws-lc-sys | 0.45.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) |
| aws-runtime | 1.5.17 | Apache-2.0 |
| aws-sdk-signin | 1.2.0 | Apache-2.0 |
| aws-sdk-sso | 1.91.0 | Apache-2.0 |
| aws-sdk-ssooidc | 1.93.0 | Apache-2.0 |
| aws-sdk-sts | 1.95.0 | Apache-2.0 |
| aws-sigv4 | 1.3.7 | Apache-2.0 |
| aws-smithy-async | 1.2.14 | Apache-2.0 |
| aws-smithy-http-client | 1.1.12 | Apache-2.0 |
| aws-smithy-http | 0.62.6 | Apache-2.0 |
| aws-smithy-json | 0.61.9 | Apache-2.0 |
| aws-smithy-observability | 0.1.5 | Apache-2.0 |
| aws-smithy-query | 0.60.9 | Apache-2.0 |
| aws-smithy-runtime-api-macros | 1.0.0 | Apache-2.0 |
| aws-smithy-runtime-api | 1.12.0 | Apache-2.0 |
| aws-smithy-runtime | 1.9.5 | Apache-2.0 |
| aws-smithy-types | 1.4.7 | Apache-2.0 |
| aws-smithy-xml | 0.60.13 | Apache-2.0 |
| aws-types | 1.3.11 | Apache-2.0 |
| axum-core | 0.5.6 | MIT |
| axum | 0.8.8 | MIT |
| backtrace | 0.3.76 | MIT OR Apache-2.0 |
| base16ct | 0.2.0 | Apache-2.0 OR MIT |
| base64-simd | 0.8.0 | MIT |
| base64 | 0.22.1 | MIT OR Apache-2.0 |
| base64 | 0.23.0 | MIT OR Apache-2.0 |
| base64ct | 1.8.3 | Apache-2.0 OR MIT |
| basic-toml | 0.1.10 | MIT OR Apache-2.0 |
| bech32 | 0.11.1 | MIT |
| beef | 0.5.2 | MIT OR Apache-2.0 |
| bincode | 1.3.3 | MIT |
| bit-set | 0.8.0 | Apache-2.0 OR MIT |
| bit-vec | 0.8.0 | Apache-2.0 OR MIT |
| bitflags | 1.3.2 | MIT/Apache-2.0 |
| bitflags | 2.13.1 | MIT OR Apache-2.0 |
| blake2 | 0.10.6 | MIT OR Apache-2.0 |
| blake3 | 1.8.2 | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 |
| block-buffer | 0.12.0 | MIT OR Apache-2.0 |
| block-padding | 0.3.3 | MIT OR Apache-2.0 |
| blocking | 1.6.2 | Apache-2.0 OR MIT |
| bm25 | 2.3.2 | MIT |
| bstr | 1.12.1 | MIT OR Apache-2.0 |
| bumpalo | 3.19.1 | MIT OR Apache-2.0 |
| bytemuck | 1.25.0 | Zlib OR Apache-2.0 OR MIT |
| bytemuck_derive | 1.10.2 | Zlib OR Apache-2.0 OR MIT |
| byteorder-lite | 0.1.0 | Unlicense OR MIT |
| byteorder | 1.5.0 | Unlicense OR MIT |
| bytes-utils | 0.1.4 | Apache-2.0/MIT |
| bytes | 1.12.1 | MIT |
| bzip2-sys | 0.1.13+1.0.8 | MIT/Apache-2.0 |
| bzip2 | 0.6.1 | MIT OR Apache-2.0 |
| cached | 0.56.0 | MIT |
| cached_proc_macro | 0.25.0 | MIT |
| cached_proc_macro_types | 0.1.1 | MIT |
| cap-fs-ext | 3.4.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cap-primitives | 3.4.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| cap-std | 3.4.6 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| caseless | 0.2.2 | MIT |
| castaway | 0.2.4 | MIT |
| cbc | 0.1.2 | MIT OR Apache-2.0 |
| cc | 1.2.55 | MIT OR Apache-2.0 |
| cfg-if | 1.0.4 | MIT OR Apache-2.0 |
| cfg_aliases | 0.1.1 | MIT |
| cfg_aliases | 0.2.1 | MIT |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 |
| chacha20 | 0.9.1 | Apache-2.0 OR MIT |
| chacha20poly1305 | 0.10.1 | Apache-2.0 OR MIT |
| chardetng | 0.1.17 | Apache-2.0 OR MIT |
| chrono | 0.4.43 | MIT OR Apache-2.0 |
| chunked_transfer | 1.5.0 | MIT OR Apache-2.0 |
| cidr | 0.3.2 | MIT |
| cipher | 0.4.4 | MIT OR Apache-2.0 |
| cipher | 0.5.2 | MIT OR Apache-2.0 |
| clap | 4.5.58 | MIT OR Apache-2.0 |
| clap_builder | 4.5.58 | MIT OR Apache-2.0 |
| clap_derive | 4.5.55 | MIT OR Apache-2.0 |
| clap_lex | 1.0.0 | MIT OR Apache-2.0 |
| clatter | 2.2.0 | MIT |
| clru | 0.6.3 | MIT |
| cmake | 0.1.57 | MIT OR Apache-2.0 |
| cmov | 0.5.3 | Apache-2.0 OR MIT |
| cmp_any | 0.8.1 | MIT OR Apache-2.0 |
| cobs | 0.3.0 | MIT OR Apache-2.0 |
| color-eyre | 0.6.5 | MIT OR Apache-2.0 |
| color-spantrace | 0.3.0 | MIT OR Apache-2.0 |
| color_quant | 1.1.0 | MIT |
| colorchoice | 1.0.4 | MIT OR Apache-2.0 |
| compact_str | 0.9.1 | MIT |
| compression-codecs | 0.4.39 | MIT OR Apache-2.0 |
| compression-core | 0.4.34 | MIT OR Apache-2.0 |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT |
| const-hex | 1.17.0 | MIT OR Apache-2.0 |
| const-oid | 0.10.2 | Apache-2.0 OR MIT |
| const-oid | 0.9.6 | Apache-2.0 OR MIT |
| const_format | 0.2.35 | Zlib |
| const_format_proc_macros | 0.2.34 | Zlib |
| constant_time_eq | 0.3.1 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| constant_time_eq | 0.6.1 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| convert_case | 0.10.0 | MIT |
| convert_case | 0.6.0 | MIT |
| cookie-factory | 0.3.3 | MIT |
| cookie | 0.18.3 | MIT OR Apache-2.0 |
| cookie_store | 0.22.1 | MIT OR Apache-2.0 |
| cpubits | 0.1.1 | MIT OR Apache-2.0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 |
| cpufeatures | 0.3.0 | MIT OR Apache-2.0 |
| crc-catalog | 2.4.0 | MIT OR Apache-2.0 |
| crc32fast | 1.5.0 | MIT OR Apache-2.0 |
| crc | 3.4.0 | MIT OR Apache-2.0 |
| critical-section | 1.2.0 | MIT OR Apache-2.0 |
| crossbeam-channel | 0.5.15 | MIT OR Apache-2.0 |
| crossbeam-deque | 0.8.6 | MIT OR Apache-2.0 |
| crossbeam-epoch | 0.9.20 | MIT OR Apache-2.0 |
| crossbeam-queue | 0.3.12 | MIT OR Apache-2.0 |
| crossbeam-utils | 0.8.21 | MIT OR Apache-2.0 |
| crypto-bigint | 0.5.5 | Apache-2.0 OR MIT |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 |
| crypto_box | 0.9.1 | Apache-2.0 OR MIT |
| crypto_secretbox | 0.1.1 | Apache-2.0 OR MIT |
| csv-core | 0.1.13 | Unlicense/MIT |
| csv | 1.4.0 | Unlicense/MIT |
| ctor | 1.0.6 | Apache-2.0 OR MIT |
| ctr | 0.9.2 | MIT OR Apache-2.0 |
| ctutils | 0.4.5 | Apache-2.0 OR MIT |
| curve25519-dalek-derive | 0.1.1 | MIT/Apache-2.0 |
| curve25519-dalek | 4.1.3 | BSD-3-Clause |
| darling | 0.20.11 | MIT |
| darling | 0.21.3 | MIT |
| darling | 0.23.0 | MIT |
| darling | 0.24.0 | MIT |
| darling_core | 0.20.11 | MIT |
| darling_core | 0.21.3 | MIT |
| darling_core | 0.23.0 | MIT |
| darling_core | 0.24.0 | MIT |
| darling_macro | 0.20.11 | MIT |
| darling_macro | 0.21.3 | MIT |
| darling_macro | 0.23.0 | MIT |
| darling_macro | 0.24.0 | MIT |
| dashmap | 6.1.0 | MIT |
| data-encoding | 2.10.0 | MIT |
| debugid | 0.8.0 | Apache-2.0 |
| debugserver-types | 0.5.0 | MIT |
| deflate64 | 0.1.10 | MIT |
| der-parser | 10.0.0 | MIT OR Apache-2.0 |
| der | 0.7.10 | Apache-2.0 OR MIT |
| der | 0.8.3 | Apache-2.0 OR MIT |
| deranged | 0.5.9 | MIT OR Apache-2.0 |
| derivative | 2.2.0 | MIT/Apache-2.0 |
| derive_more-impl | 1.0.0 | MIT |
| derive_more-impl | 2.1.1 | MIT |
| derive_more | 1.0.0 | MIT |
| derive_more | 2.1.1 | MIT |
| deunicode | 1.6.2 | BSD-3-Clause |
| diffy | 0.4.2 | MIT OR Apache-2.0 |
| digest | 0.10.7 | MIT OR Apache-2.0 |
| digest | 0.11.3 | MIT OR Apache-2.0 |
| dirs-next | 2.0.0 | MIT OR Apache-2.0 |
| dirs-sys-next | 0.1.2 | MIT OR Apache-2.0 |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 |
| dirs | 6.0.0 | MIT OR Apache-2.0 |
| display_container | 0.9.0 | MIT OR Apache-2.0 |
| displaydoc | 0.2.5 | MIT OR Apache-2.0 |
| dns-lookup | 3.0.1 | MIT/Apache-2.0 |
| document-features | 0.2.12 | MIT OR Apache-2.0 |
| dotenvy | 0.15.7 | MIT |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 |
| dupe | 0.9.1 | MIT OR Apache-2.0 |
| dupe_derive | 0.9.1 | MIT OR Apache-2.0 |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 |
| ecdsa | 0.16.9 | Apache-2.0 OR MIT |
| ed25519-dalek | 2.2.0 | BSD-3-Clause |
| ed25519 | 2.2.3 | Apache-2.0 OR MIT |
| either | 1.15.0 | MIT OR Apache-2.0 |
| elliptic-curve | 0.13.8 | Apache-2.0 OR MIT |
| encoding_rs | 0.8.35 | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| endi | 1.1.1 | MIT |
| endian-type | 0.1.2 | MIT |
| endian-type | 0.2.0 | MIT |
| enum-as-inner | 0.6.1 | MIT/Apache-2.0 |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 |
| env_filter | 1.0.0 | MIT OR Apache-2.0 |
| env_home | 0.1.0 | MIT OR Apache-2.0 |
| env_logger | 0.11.9 | MIT OR Apache-2.0 |
| equivalent | 1.0.2 | Apache-2.0 OR MIT |
| erased-serde | 0.3.31 | MIT OR Apache-2.0 |
| erased-serde | 0.4.10 | MIT OR Apache-2.0 |
| errno | 0.3.14 | MIT OR Apache-2.0 |
| etherparse | 0.21.1 | MIT OR Apache-2.0 |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT |
| event-listener | 5.4.1 | Apache-2.0 OR MIT |
| eventsource-stream | 0.2.3 | MIT OR Apache-2.0 |
| extended | 0.1.0 | MIT |
| eyre | 0.6.12 | MIT OR Apache-2.0 |
| fancy-regex | 0.16.2 | MIT |
| faster-hex | 0.10.1 | MIT |
| fastrand | 2.5.0 | Apache-2.0 OR MIT |
| fd-lock | 4.0.4 | MIT OR Apache-2.0 |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 |
| ff | 0.13.1 | MIT/Apache-2.0 |
| file-id | 0.2.3 | MIT OR Apache-2.0 |
| filedescriptor | 0.8.3 | MIT |
| filetime | 0.2.27 | MIT/Apache-2.0 |
| find-crate | 0.6.3 | Apache-2.0 OR MIT |
| find-msvc-tools | 0.1.9 | MIT OR Apache-2.0 |
| fixed_decimal | 0.7.2 | Unicode-3.0 |
| fixedbitset | 0.5.7 | MIT OR Apache-2.0 |
| flatbuffers | 25.12.19 | Apache-2.0 |
| flate2 | 1.1.8 | MIT OR Apache-2.0 |
| fluent-bundle | 0.16.0 | Apache-2.0 OR MIT |
| fluent-langneg | 0.13.1 | Apache-2.0 OR MIT |
| fluent-syntax | 0.12.0 | Apache-2.0 OR MIT |
| fluent-uri | 0.1.4 | MIT |
| fluent | 0.17.0 | Apache-2.0 OR MIT |
| flume | 0.12.0 | Apache-2.0/MIT |
| fnv | 1.0.7 | Apache-2.0 / MIT |
| foldhash | 0.1.5 | Zlib |
| foldhash | 0.2.0 | Zlib |
| foreign-types-shared | 0.1.1 | MIT/Apache-2.0 |
| foreign-types | 0.3.2 | MIT/Apache-2.0 |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 |
| fs-set-times | 0.20.3 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| fs_extra | 1.3.0 | MIT |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 |
| futures-core | 0.3.34 | MIT OR Apache-2.0 |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 |
| futures-intrusive | 0.5.0 | MIT OR Apache-2.0 |
| futures-io | 0.3.34 | MIT OR Apache-2.0 |
| futures-lite | 2.6.1 | Apache-2.0 OR MIT |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 |
| futures-task | 0.3.34 | MIT OR Apache-2.0 |
| futures-util | 0.3.34 | MIT OR Apache-2.0 |
| futures | 0.3.34 | MIT OR Apache-2.0 |
| fxhash | 0.2.1 | Apache-2.0/MIT |
| generic-array | 0.14.7 | MIT |
| gethostname | 1.1.0 | Apache-2.0 |
| getrandom | 0.2.17 | MIT OR Apache-2.0 |
| getrandom | 0.3.4 | MIT OR Apache-2.0 |
| getrandom | 0.4.2 | MIT OR Apache-2.0 |
| ghash | 0.5.1 | Apache-2.0 OR MIT |
| gif | 0.14.1 | MIT OR Apache-2.0 |
| gimli | 0.32.3 | MIT OR Apache-2.0 |
| gix-actor | 0.44.0 | MIT OR Apache-2.0 |
| gix-chunk | 0.10.0 | MIT OR Apache-2.0 |
| gix-command | 0.12.0 | MIT OR Apache-2.0 |
| gix-commitgraph | 0.41.0 | MIT OR Apache-2.0 |
| gix-config-value | 0.21.0 | MIT OR Apache-2.0 |
| gix-config | 0.62.0 | MIT OR Apache-2.0 |
| gix-date | 0.18.0 | MIT OR Apache-2.0 |
| gix-diff | 0.69.0 | MIT OR Apache-2.0 |
| gix-discover | 0.57.0 | MIT OR Apache-2.0 |
| gix-error | 0.5.0 | MIT OR Apache-2.0 |
| gix-fs | 0.24.0 | MIT OR Apache-2.0 |
| gix-glob | 0.29.0 | MIT OR Apache-2.0 |
| gix-hash | 0.28.0 | MIT OR Apache-2.0 |
| gix-hashtable | 0.18.0 | MIT OR Apache-2.0 |
| gix-lock | 26.0.0 | MIT OR Apache-2.0 |
| gix-macros | 0.2.0 | MIT OR Apache-2.0 |
| gix-object | 0.66.0 | MIT OR Apache-2.0 |
| gix-odb | 0.86.0 | MIT OR Apache-2.0 |
| gix-pack | 0.76.0 | MIT OR Apache-2.0 |
| gix-packetline | 0.24.0 | MIT OR Apache-2.0 |
| gix-parallel | 0.50.0 | MIT OR Apache-2.0 |
| gix-path | 0.14.0 | MIT OR Apache-2.0 |
| gix-protocol | 0.67.0 | MIT OR Apache-2.0 |
| gix-quote | 0.10.0 | MIT OR Apache-2.0 |
| gix-ref | 0.69.0 | MIT OR Apache-2.0 |
| gix-refspec | 0.47.0 | MIT OR Apache-2.0 |
| gix-revision | 0.51.0 | MIT OR Apache-2.0 |
| gix-revwalk | 0.37.0 | MIT OR Apache-2.0 |
| gix-sec | 0.16.0 | MIT OR Apache-2.0 |
| gix-shallow | 0.15.0 | MIT OR Apache-2.0 |
| gix-tempfile | 26.0.0 | MIT OR Apache-2.0 |
| gix-trace | 0.3.0 | MIT OR Apache-2.0 |
| gix-transport | 0.61.0 | MIT OR Apache-2.0 |
| gix-traverse | 0.63.0 | MIT OR Apache-2.0 |
| gix-url | 0.40.0 | MIT OR Apache-2.0 |
| gix-utils | 0.5.0 | MIT OR Apache-2.0 |
| gix-validate | 0.13.0 | MIT OR Apache-2.0 |
| gix-zlib | 0.3.0 | MIT OR Apache-2.0 |
| gix | 0.89.0 | MIT OR Apache-2.0 |
| glob | 0.3.3 | MIT OR Apache-2.0 |
| globset | 0.4.18 | Unlicense OR MIT |
| group | 0.13.0 | MIT/Apache-2.0 |
| h2 | 0.4.19 | MIT |
| hash32 | 0.2.1 | MIT OR Apache-2.0 |
| hash32 | 0.3.1 | MIT OR Apache-2.0 |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 |
| hashbrown | 0.17.1 | MIT OR Apache-2.0 |
| hashlink | 0.11.0 | MIT OR Apache-2.0 |
| headers-core | 0.3.0 | MIT |
| headers | 0.4.1 | MIT |
| heapless | 0.7.17 | MIT OR Apache-2.0 |
| heapless | 0.8.0 | MIT OR Apache-2.0 |
| heapless | 0.9.3 | MIT OR Apache-2.0 |
| heck | 0.5.0 | MIT OR Apache-2.0 |
| hex | 0.4.3 | MIT OR Apache-2.0 |
| hickory-proto | 0.25.2 | MIT OR Apache-2.0 |
| hickory-proto | 0.26.3 | MIT OR Apache-2.0 |
| hickory-resolver | 0.25.2 | MIT OR Apache-2.0 |
| hkdf | 0.12.4 | MIT OR Apache-2.0 |
| hmac | 0.12.1 | MIT OR Apache-2.0 |
| hmac | 0.13.0 | MIT OR Apache-2.0 |
| home | 0.5.12 | MIT OR Apache-2.0 |
| hpke | 0.12.0 | MIT/Apache-2.0 |
| http-body-util | 0.1.3 | MIT |
| http-body | 0.4.6 | MIT |
| http-body | 1.0.1 | MIT |
| http-range-header | 0.4.2 | MIT |
| http | 0.2.12 | MIT OR Apache-2.0 |
| http | 1.4.0 | MIT OR Apache-2.0 |
| httparse | 1.10.1 | MIT OR Apache-2.0 |
| httpdate | 1.0.3 | MIT OR Apache-2.0 |
| hybrid-array | 0.2.3 | MIT OR Apache-2.0 |
| hybrid-array | 0.4.12 | MIT OR Apache-2.0 |
| hyper-rustls | 0.27.7 | Apache-2.0 OR ISC OR MIT |
| hyper-timeout | 0.5.2 | MIT OR Apache-2.0 |
| hyper-tls | 0.6.0 | MIT/Apache-2.0 |
| hyper-util | 0.1.20 | MIT |
| hyper | 1.11.1 | MIT |
| i18n-config | 0.4.8 | MIT |
| i18n-embed-fl | 0.10.1 | MIT |
| i18n-embed-impl | 0.8.4 | MIT |
| i18n-embed | 0.16.0 | MIT |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 |
| icu_collections | 2.2.0 | Unicode-3.0 |
| icu_decimal | 2.2.0 | Unicode-3.0 |
| icu_decimal_data | 2.2.0 | Unicode-3.0 |
| icu_locale | 2.2.0 | Unicode-3.0 |
| icu_locale_core | 2.2.0 | Unicode-3.0 |
| icu_locale_data | 2.2.0 | Unicode-3.0 |
| icu_normalizer | 2.2.0 | Unicode-3.0 |
| icu_normalizer_data | 2.2.0 | Unicode-3.0 |
| icu_properties | 2.2.0 | Unicode-3.0 |
| icu_properties_data | 2.2.0 | Unicode-3.0 |
| icu_provider | 2.2.0 | Unicode-3.0 |
| ident_case | 1.0.1 | MIT/Apache-2.0 |
| idna | 1.1.0 | MIT OR Apache-2.0 |
| idna_adapter | 1.2.1 | Apache-2.0 OR MIT |
| ignore | 0.4.30 | Unlicense OR MIT |
| image-webp | 0.2.4 | MIT OR Apache-2.0 |
| image | 0.25.9 | MIT OR Apache-2.0 |
| include_dir | 0.7.4 | MIT |
| include_dir_macros | 0.7.4 | MIT |
| indenter | 0.3.4 | MIT OR Apache-2.0 |
| indexmap | 2.14.0 | Apache-2.0 OR MIT |
| indoc | 2.0.7 | MIT OR Apache-2.0 |
| inotify-sys | 0.1.5 | ISC |
| inotify | 0.11.0 | ISC |
| inout | 0.1.4 | MIT OR Apache-2.0 |
| inout | 0.2.2 | MIT OR Apache-2.0 |
| instability | 0.3.11 | MIT |
| intl-memoizer | 0.5.3 | Apache-2.0 OR MIT |
| intl_pluralrules | 7.0.2 | Apache-2.0/MIT |
| inventory | 0.3.24 | MIT OR Apache-2.0 |
| io-extras | 0.18.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| io-lifetimes | 2.0.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| io_tee | 0.1.1 | MIT OR Apache-2.0 |
| ipnet | 2.11.0 | MIT OR Apache-2.0 |
| iri-string | 0.7.10 | MIT OR Apache-2.0 |
| is-terminal | 0.4.17 | MIT |
| is_ci | 1.2.0 | ISC |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 |
| itertools | 0.14.0 | MIT OR Apache-2.0 |
| itoa | 1.0.17 | MIT OR Apache-2.0 |
| jiff-core | 0.1.1 | Unlicense OR MIT |
| jiff | 0.2.38 | Unlicense OR MIT |
| jobserver | 0.1.34 | MIT OR Apache-2.0 |
| jsonptr | 0.7.1 | MIT OR Apache-2.0 |
| jsonwebtoken | 9.3.1 | MIT |
| kasuari | 0.4.12 | MIT OR Apache-2.0 |
| keccak | 0.1.6 | Apache-2.0 OR MIT |
| kem | 0.3.0-pre.0 | Apache-2.0 OR MIT |
| keyring | 3.6.3 | MIT OR Apache-2.0 |
| landlock | 0.4.4 | MIT OR Apache-2.0 |
| lazy_static | 1.5.0 | MIT OR Apache-2.0 |
| libbz2-rs-sys | 0.2.5 | bzip2-1.0.6 |
| libc | 0.2.186 | MIT OR Apache-2.0 |
| libsqlite3-sys | 0.39.1 | MIT |
| line-clipping | 0.3.7 | MIT OR Apache-2.0 |
| link-section | 0.17.2 | Apache-2.0 OR MIT |
| linkify | 0.11.0 | MIT OR Apache-2.0 |
| linktime-proc-macro | 0.1.0 | Apache-2.0 OR MIT |
| linux-keyutils | 0.2.4 | Apache-2.0 OR MIT |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| litemap | 0.8.1 | Unicode-3.0 |
| litrs | 1.0.0 | MIT OR Apache-2.0 |
| lock_api | 0.4.14 | MIT OR Apache-2.0 |
| lock_free_hashtable | 0.1.4 | MIT OR Apache-2.0 |
| log | 0.4.34 | MIT OR Apache-2.0 |
| logos-codegen | 0.15.1 | MIT OR Apache-2.0 |
| logos-derive | 0.15.1 | MIT OR Apache-2.0 |
| logos | 0.15.1 | MIT OR Apache-2.0 |
| lru | 0.18.2 | MIT |
| lsp-types | 0.97.0 | MIT |
| lzma-rust2 | 0.22.0 | Apache-2.0 |
| managed | 0.8.0 | 0BSD |
| maplit | 1.0.2 | MIT/Apache-2.0 |
| matchers | 0.2.0 | MIT |
| matchit | 0.8.4 | MIT AND BSD-3-Clause |
| matchit | 0.9.1 | MIT AND BSD-3-Clause |
| maybe-owned | 0.3.4 | MIT OR Apache-2.0 |
| md5 | 0.8.0 | Apache-2.0/MIT |
| memchr | 2.8.1 | Unlicense OR MIT |
| memmap2 | 0.9.11 | MIT OR Apache-2.0 |
| memoffset | 0.9.1 | MIT |
| mime | 0.3.17 | MIT OR Apache-2.0 |
| mime_guess | 2.0.5 | MIT |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 |
| mio | 1.2.4 | MIT |
| ml-kem | 0.2.3 | Apache-2.0 OR MIT |
| moka | 0.12.13 | (MIT OR Apache-2.0) AND Apache-2.0 |
| moxcms | 0.7.11 | BSD-3-Clause OR Apache-2.0 |
| multimap | 0.10.1 | MIT OR Apache-2.0 |
| native-tls | 0.2.14 | MIT OR Apache-2.0 |
| new_debug_unreachable | 1.0.6 | MIT |
| nibble_vec | 0.1.0 | MIT |
| nix | 0.28.0 | MIT |
| nix | 0.29.0 | MIT |
| nix | 0.30.1 | MIT |
| nix | 0.31.3 | MIT |
| nom | 7.1.3 | MIT |
| nom | 8.0.0 | MIT |
| nonempty | 0.12.0 | MIT |
| notify-types | 2.1.0 | MIT OR Apache-2.0 |
| notify | 8.2.0 | CC0-1.0 |
| nu-ansi-term | 0.50.3 | MIT |
| num-bigint | 0.4.6 | MIT OR Apache-2.0 |
| num-complex | 0.4.6 | MIT OR Apache-2.0 |
| num-conv | 0.2.2 | MIT OR Apache-2.0 |
| num-integer | 0.1.46 | MIT OR Apache-2.0 |
| num-iter | 0.1.45 | MIT OR Apache-2.0 |
| num-rational | 0.4.2 | MIT OR Apache-2.0 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 |
| num | 0.4.3 | MIT OR Apache-2.0 |
| num_threads | 0.1.7 | MIT OR Apache-2.0 |
| oai-statsig-rust-client | 0.1.1 | Apache-2.0 |
| oauth2 | 5.0.0 | MIT OR Apache-2.0 |
| object | 0.37.3 | Apache-2.0 OR MIT |
| oid-registry | 0.8.1 | MIT OR Apache-2.0 |
| once_cell | 1.21.4 | MIT OR Apache-2.0 |
| onig | 6.5.1 | MIT |
| onig_sys | 69.9.1 | MIT |
| opaque-debug | 0.3.1 | MIT OR Apache-2.0 |
| openssl-macros | 0.1.1 | MIT/Apache-2.0 |
| openssl-probe | 0.1.6 | MIT/Apache-2.0 |
| openssl-probe | 0.2.1 | MIT OR Apache-2.0 |
| openssl-sys | 0.9.118 | MIT |
| openssl | 0.10.82 | Apache-2.0 |
| opentelemetry-appender-tracing | 0.31.1 | Apache-2.0 |
| opentelemetry-http | 0.31.0 | Apache-2.0 |
| opentelemetry-otlp | 0.31.0 | Apache-2.0 |
| opentelemetry-proto | 0.31.0 | Apache-2.0 |
| opentelemetry-semantic-conventions | 0.31.0 | Apache-2.0 |
| opentelemetry | 0.31.0 | Apache-2.0 |
| opentelemetry_sdk | 0.31.0 | Apache-2.0 |
| option-ext | 0.2.0 | MPL-2.0 |
| ordered-stream | 0.2.0 | MIT OR Apache-2.0 |
| os_info | 3.14.0 | MIT |
| os_pipe | 1.2.3 | MIT |
| outref | 0.5.2 | MIT |
| owo-colors | 4.3.0 | MIT |
| p256 | 0.13.2 | Apache-2.0 OR MIT |
| pagable | 0.4.1 | Apache-2.0 |
| pagable_derive | 0.4.1 | Apache-2.0 |
| parking | 2.2.1 | Apache-2.0 OR MIT |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 |
| paste | 1.0.15 | MIT OR Apache-2.0 |
| pastey | 0.2.1 | MIT OR Apache-2.0 |
| pathdiff | 0.2.3 | MIT/Apache-2.0 |
| pbkdf2 | 0.12.2 | MIT OR Apache-2.0 |
| pbkdf2 | 0.13.0 | MIT OR Apache-2.0 |
| pem-rfc7468 | 0.7.0 | Apache-2.0 OR MIT |
| pem-rfc7468 | 1.0.0 | Apache-2.0 OR MIT |
| pem | 3.0.6 | MIT |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 |
| petgraph | 0.8.3 | MIT OR Apache-2.0 |
| phf_shared | 0.14.0 | MIT |
| pin-project-internal | 1.1.10 | Apache-2.0 OR MIT |
| pin-project-lite | 0.2.16 | Apache-2.0 OR MIT |
| pin-project | 1.1.10 | Apache-2.0 OR MIT |
| pin-utils | 0.1.0 | MIT OR Apache-2.0 |
| piper | 0.2.4 | MIT OR Apache-2.0 |
| pkcs8 | 0.10.2 | Apache-2.0 OR MIT |
| pkg-config | 0.3.32 | MIT OR Apache-2.0 |
| plist | 1.10.0 | MIT |
| png | 0.18.1 | MIT OR Apache-2.0 |
| polling | 3.11.0 | Apache-2.0 OR MIT |
| poly1305 | 0.8.0 | Apache-2.0 OR MIT |
| polyval | 0.6.2 | Apache-2.0 OR MIT |
| portable-atomic | 1.13.1 | Apache-2.0 OR MIT |
| portable-pty | 0.9.0 | MIT |
| postcard | 1.1.3 | MIT OR Apache-2.0 |
| potential_utf | 0.1.4 | Unicode-3.0 |
| powerfmt | 0.2.0 | MIT OR Apache-2.0 |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 |
| precomputed-hash | 0.1.1 | MIT |
| prettyplease | 0.2.37 | MIT OR Apache-2.0 |
| primeorder | 0.13.6 | Apache-2.0 OR MIT |
| proc-macro-crate | 3.4.0 | MIT OR Apache-2.0 |
| proc-macro-error-attr3 | 3.1.1 | MIT OR Apache-2.0 |
| proc-macro-error3 | 3.1.1 | MIT OR Apache-2.0 |
| proc-macro2 | 1.0.106 | MIT OR Apache-2.0 |
| process-wrap | 10.0.0 | Apache-2.0 OR MIT |
| prodash | 31.0.1 | MIT |
| prost-build | 0.14.3 | Apache-2.0 |
| prost-derive | 0.14.3 | Apache-2.0 |
| prost-types | 0.14.3 | Apache-2.0 |
| prost | 0.14.3 | Apache-2.0 |
| protoc-bin-vendored-linux-aarch_64 | 3.2.0 | MIT |
| protoc-bin-vendored-linux-ppcle_64 | 3.2.0 | MIT |
| protoc-bin-vendored-linux-s390_64 | 3.2.0 | MIT |
| protoc-bin-vendored-linux-x86_32 | 3.2.0 | MIT |
| protoc-bin-vendored-linux-x86_64 | 3.2.0 | MIT |
| protoc-bin-vendored-macos-aarch_64 | 3.2.0 | MIT |
| protoc-bin-vendored-macos-x86_64 | 3.2.0 | MIT |
| protoc-bin-vendored-win32 | 3.2.0 | MIT |
| protoc-bin-vendored | 3.2.0 | MIT |
| psl-types | 2.0.11 | MIT/Apache-2.0 |
| psl | 2.1.184 | MIT/Apache-2.0 |
| publicsuffix | 2.3.0 | MIT/Apache-2.0 |
| pulldown-cmark-escape | 0.10.1 | MIT |
| pulldown-cmark | 0.10.3 | MIT |
| pxfm | 0.1.27 | BSD-3-Clause OR Apache-2.0 |
| quick-error | 2.0.1 | MIT/Apache-2.0 |
| quick-xml | 0.41.0 | MIT |
| quickcheck | 1.1.0 | Unlicense OR MIT |
| quote | 1.0.45 | MIT OR Apache-2.0 |
| radix_trie | 0.2.1 | MIT |
| radix_trie | 0.3.0 | MIT |
| rama-core | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-dns | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-error | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-http-backend | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-http-core | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-http-headers | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-http-types | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-http | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-macros | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-net | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-socks5 | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-tcp | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-tls-rustls | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-udp | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-unix | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rama-utils | 0.3.0-alpha.4 | MIT OR Apache-2.0 |
| rand | 0.10.1 | MIT OR Apache-2.0 |
| rand | 0.8.6 | MIT OR Apache-2.0 |
| rand | 0.9.3 | MIT OR Apache-2.0 |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 |
| rand_core | 0.10.1 | MIT OR Apache-2.0 |
| rand_core | 0.6.4 | MIT OR Apache-2.0 |
| rand_core | 0.9.5 | MIT OR Apache-2.0 |
| rand_regex | 0.18.1 | MIT |
| ratatui-core | 0.1.2 | MIT |
| ratatui-crossterm | 0.1.2 | MIT |
| ratatui-macros | 0.7.2 | MIT |
| ratatui-widgets | 0.3.2 | MIT |
| ratatui | 0.30.2 | MIT |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 |
| rayon | 1.11.0 | MIT OR Apache-2.0 |
| rcgen | 0.14.9 | MIT OR Apache-2.0 |
| ref-cast-impl | 1.0.25 | MIT OR Apache-2.0 |
| ref-cast | 1.0.25 | MIT OR Apache-2.0 |
| regex-automata | 0.4.13 | MIT OR Apache-2.0 |
| regex-lite | 0.1.8 | MIT OR Apache-2.0 |
| regex-syntax | 0.8.8 | MIT OR Apache-2.0 |
| regex | 1.12.3 | MIT OR Apache-2.0 |
| reqwest | 0.12.28 | MIT OR Apache-2.0 |
| reqwest | 0.13.4 | MIT OR Apache-2.0 |
| resolv-conf | 0.7.6 | MIT OR Apache-2.0 |
| rfc6979 | 0.4.0 | Apache-2.0 OR MIT |
| ring | 0.17.14 | Apache-2.0 AND ISC |
| rust-embed-impl | 8.11.0 | MIT |
| rust-embed-utils | 8.11.0 | MIT |
| rust-embed | 8.11.0 | MIT |
| rust-stemmers | 1.2.0 | MIT/BSD-3-Clause |
| rustc-demangle | 0.1.27 | MIT/Apache-2.0 |
| rustc-hash | 2.1.1 | Apache-2.0 OR MIT |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 |
| rusticata-macros | 4.1.0 | MIT/Apache-2.0 |
| rustix-linux-procfs | 0.1.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| rustix | 1.1.4 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT |
| rustls-native-certs | 0.8.3 | Apache-2.0 OR ISC OR MIT |
| rustls-pki-types | 1.14.0 | MIT OR Apache-2.0 |
| rustls-webpki | 0.103.16 | ISC |
| rustls | 0.23.46 | Apache-2.0 OR ISC OR MIT |
| rustversion | 1.0.22 | MIT OR Apache-2.0 |
| rustyline | 14.0.0 | MIT |
| ryu | 1.0.22 | Apache-2.0 OR BSL-1.0 |
| salsa20 | 0.10.2 | MIT OR Apache-2.0 |
| same-file | 1.0.6 | Unlicense/MIT |
| schemafy | 0.5.2 | MIT |
| schemafy_core | 0.5.2 | MIT |
| schemafy_lib | 0.5.2 | MIT |
| schemars | 0.8.22 | MIT |
| schemars | 1.2.1 | MIT |
| schemars_derive | 0.8.22 | MIT |
| schemars_derive | 1.2.1 | MIT |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 |
| scrypt | 0.11.0 | MIT OR Apache-2.0 |
| sec1 | 0.7.3 | Apache-2.0 OR MIT |
| seccompiler | 0.5.0 | Apache-2.0 OR BSD-3-Clause |
| secrecy | 0.10.3 | Apache-2.0 OR MIT |
| secret-service | 4.0.0 | MIT OR Apache-2.0 |
| self_cell | 1.2.2 | Apache-2.0 OR GPL-2.0-only |
| semver | 1.0.27 | MIT OR Apache-2.0 |
| sentry-core | 0.46.1 | MIT |
| sentry-types | 0.46.1 | MIT |
| sentry | 0.46.1 | MIT |
| sequence_trie | 0.3.6 | MIT/Apache-2.0 |
| serde | 1.0.228 | MIT OR Apache-2.0 |
| serde_core | 1.0.228 | MIT OR Apache-2.0 |
| serde_derive | 1.0.228 | MIT OR Apache-2.0 |
| serde_derive_internals | 0.29.1 | MIT OR Apache-2.0 |
| serde_html_form | 0.3.2 | MIT |
| serde_ignored | 0.1.14 | MIT OR Apache-2.0 |
| serde_json | 1.0.149 | MIT OR Apache-2.0 |
| serde_path_to_error | 0.1.20 | MIT OR Apache-2.0 |
| serde_repr | 0.1.20 | MIT OR Apache-2.0 |
| serde_spanned | 1.0.4 | MIT OR Apache-2.0 |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 |
| serde_with | 3.17.0 | MIT OR Apache-2.0 |
| serde_with_macros | 3.17.0 | MIT OR Apache-2.0 |
| serde_yaml | 0.9.34+deprecated | MIT OR Apache-2.0 |
| serial2 | 0.2.33 | BSD-2-Clause OR Apache-2.0 |
| sha1 | 0.10.6 | MIT OR Apache-2.0 |
| sha1 | 0.11.0 | MIT OR Apache-2.0 |
| sha1_smol | 1.0.1 | BSD-3-Clause |
| sha1dc | 0.1.5 | MIT OR Apache-2.0 |
| sha2 | 0.10.9 | MIT OR Apache-2.0 |
| sha2 | 0.11.0 | MIT OR Apache-2.0 |
| sha3 | 0.10.9 | MIT OR Apache-2.0 |
| sharded-slab | 0.1.7 | MIT |
| shell-words | 1.1.1 | MIT/Apache-2.0 |
| shlex | 1.3.0 | MIT OR Apache-2.0 |
| signal-hook-mio | 0.2.5 | MIT OR Apache-2.0 |
| signal-hook-registry | 1.4.8 | MIT OR Apache-2.0 |
| signal-hook | 0.3.18 | Apache-2.0/MIT |
| signature | 2.2.0 | Apache-2.0 OR MIT |
| simd-adler32 | 0.3.8 | MIT |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 |
| similar | 2.7.0 | Apache-2.0 |
| simple_asn1 | 0.6.4 | ISC |
| siphasher | 1.0.3 | MIT/Apache-2.0 |
| slab | 0.4.12 | MIT |
| smallvec | 1.15.1 | MIT OR Apache-2.0 |
| smawk | 0.3.2 | MIT |
| smol_str | 0.3.5 | MIT OR Apache-2.0 |
| smoltcp | 0.14.0 | 0BSD |
| socket2 | 0.6.3 | MIT OR Apache-2.0 |
| socks5-protocol | 0.3.5 | MIT OR Apache-2.0 |
| sorted_vector_map | 0.2.1 | MIT OR Apache-2.0 |
| spiffe | 0.18.0 | Apache-2.0 |
| spin | 0.9.8 | MIT |
| spki | 0.7.3 | Apache-2.0 OR MIT |
| sqlx-macros-core | 0.9.0 | MIT OR Apache-2.0 |
| sqlx-macros | 0.9.0 | MIT OR Apache-2.0 |
| sqlx | 0.9.0 | MIT OR Apache-2.0 |
| sse-stream | 0.2.5 | MIT OR Apache-2.0 |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 |
| starlark | 0.14.2 | Apache-2.0 |
| starlark_derive | 0.14.2 | Apache-2.0 |
| starlark_map | 0.14.2 | Apache-2.0 |
| starlark_syntax | 0.14.2 | Apache-2.0 |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 |
| static_interner | 0.1.2 | MIT OR Apache-2.0 |
| stop-words | 0.9.0 | MIT OR Apache-2.0 |
| streaming-iterator | 0.1.9 | MIT OR Apache-2.0 |
| string_cache | 0.11.0 | MIT OR Apache-2.0 |
| strong_hash | 0.1.0 | MIT OR Apache-2.0 |
| strong_hash_derive | 0.1.0 | MIT OR Apache-2.0 |
| strsim | 0.10.0 | MIT |
| strsim | 0.11.1 | MIT |
| strum | 0.27.2 | MIT |
| strum | 0.28.0 | MIT |
| strum_macros | 0.27.2 | MIT |
| strum_macros | 0.28.0 | MIT |
| subtle | 2.6.1 | BSD-3-Clause |
| supports-color | 2.1.0 | Apache-2.0 |
| supports-color | 3.0.2 | Apache-2.0 |
| symphonia-bundle-mp3 | 0.6.0 | MPL-2.0 |
| symphonia-common | 0.6.0 | MPL-2.0 |
| symphonia-core | 0.6.0 | MPL-2.0 |
| symphonia-format-isomp4 | 0.6.0 | MPL-2.0 |
| symphonia-format-mkv | 0.6.0 | MPL-2.0 |
| symphonia-format-ogg | 0.6.0 | MPL-2.0 |
| symphonia-format-riff | 0.6.0 | MPL-2.0 |
| symphonia-metadata | 0.6.0 | MPL-2.0 |
| symphonia | 0.6.0 | MPL-2.0 |
| syn | 1.0.109 | MIT OR Apache-2.0 |
| syn | 2.0.117 | MIT OR Apache-2.0 |
| syn | 3.0.3 | MIT OR Apache-2.0 |
| sync_wrapper | 1.0.2 | Apache-2.0 |
| synstructure | 0.13.2 | MIT |
| syntect | 5.3.0 | MIT |
| sys-locale | 0.3.2 | MIT OR Apache-2.0 |
| tagptr | 0.2.0 | MIT/Apache-2.0 |
| take_mut | 0.2.2 | MIT |
| tar | 0.4.45 | MIT OR Apache-2.0 |
| tempfile | 3.27.0 | MIT OR Apache-2.0 |
| termcolor | 1.4.1 | Unlicense OR MIT |
| terminal_size | 0.4.3 | MIT OR Apache-2.0 |
| textwrap | 0.11.0 | MIT |
| textwrap | 0.16.2 | MIT |
| thiserror-impl-no-std | 2.0.2 | MIT OR Apache-2.0 |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.18 | MIT OR Apache-2.0 |
| thiserror-no-std | 2.0.2 | MIT OR Apache-2.0 |
| thiserror | 1.0.69 | MIT OR Apache-2.0 |
| thiserror | 2.0.18 | MIT OR Apache-2.0 |
| thread_local | 1.1.9 | MIT OR Apache-2.0 |
| time-core | 0.1.9 | MIT OR Apache-2.0 |
| time-macros | 0.2.32 | MIT OR Apache-2.0 |
| time | 0.3.55 | MIT OR Apache-2.0 |
| tiny_http | 0.12.0 | MIT OR Apache-2.0 |
| tinystr | 0.8.3 | Unicode-3.0 |
| tinyvec | 1.10.0 | Zlib OR Apache-2.0 OR MIT |
| tinyvec_macros | 0.1.1 | MIT OR Apache-2.0 OR Zlib |
| tokio-graceful | 0.2.2 | MIT OR Apache-2.0 |
| tokio-macros | 2.7.0 | MIT |
| tokio-native-tls | 0.3.1 | MIT |
| tokio-rustls | 0.26.4 | MIT OR Apache-2.0 |
| tokio-stream | 0.1.18 | MIT |
| tokio-test | 0.4.5 | MIT |
| tokio-util | 0.7.18 | MIT |
| tokio | 1.52.3 | MIT |
| toml | 0.5.11 | MIT/Apache-2.0 |
| toml | 0.9.11+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_datetime | 0.7.5+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_edit | 0.23.10+spec-1.0.0 | MIT OR Apache-2.0 |
| toml_edit | 0.24.0+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_parser | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 |
| toml_writer | 1.0.6+spec-1.1.0 | MIT OR Apache-2.0 |
| tonic-build | 0.14.3 | MIT |
| tonic-prost-build | 0.14.3 | MIT |
| tonic-prost | 0.14.3 | MIT |
| tonic | 0.14.3 | MIT |
| tower-http | 0.6.8 | MIT |
| tower-layer | 0.3.3 | MIT |
| tower-service | 0.3.3 | MIT |
| tower | 0.5.3 | MIT |
| tracing-appender | 0.2.4 | MIT |
| tracing-attributes | 0.1.31 | MIT |
| tracing-core | 0.1.36 | MIT |
| tracing-error | 0.2.1 | MIT |
| tracing-log | 0.2.0 | MIT |
| tracing-opentelemetry | 0.32.1 | MIT |
| tracing-serde | 0.2.0 | MIT |
| tracing-subscriber | 0.3.22 | MIT |
| tracing | 0.1.44 | MIT |
| tree-sitter-bash | 0.25.1 | MIT |
| tree-sitter-language | 0.1.7 | MIT |
| tree-sitter-powershell | 0.26.4 | MIT |
| tree-sitter | 0.25.10 | MIT |
| tree_magic_mini | 3.2.2 | MIT |
| triomphe | 0.1.15 | MIT OR Apache-2.0 |
| try-lock | 0.2.5 | MIT |
| ts-rs-macros | 11.1.0 | MIT |
| ts-rs | 11.1.0 | MIT |
| two-face | 0.5.1 | MIT OR Apache-2.0 |
| type-map | 0.5.1 | MIT/Apache-2.0 |
| typed-path | 0.12.3 | MIT OR Apache-2.0 |
| typeid | 1.0.3 | MIT OR Apache-2.0 |
| typenum | 1.20.0 | MIT OR Apache-2.0 |
| unic-langid-impl | 0.9.6 | MIT OR Apache-2.0 |
| unic-langid | 0.9.6 | MIT OR Apache-2.0 |
| unicase | 2.9.0 | MIT OR Apache-2.0 |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 |
| unicode-bom | 2.0.3 | Apache-2.0 |
| unicode-general-category | 1.1.0 | Apache-2.0 |
| unicode-ident | 1.0.22 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unicode-linebreak | 0.1.5 | Apache-2.0 |
| unicode-normalization | 0.1.25 | MIT OR Apache-2.0 |
| unicode-segmentation | 1.12.0 | MIT OR Apache-2.0 |
| unicode-truncate | 2.0.1 | MIT OR Apache-2.0 |
| unicode-width | 0.1.14 | MIT OR Apache-2.0 |
| unicode-width | 0.2.1 | MIT OR Apache-2.0 |
| unicode-xid | 0.2.6 | MIT OR Apache-2.0 |
| universal-hash | 0.5.1 | MIT OR Apache-2.0 |
| unsafe-libyaml | 0.2.11 | MIT |
| untrusted | 0.7.1 | ISC |
| untrusted | 0.9.0 | ISC |
| ureq-proto | 0.6.0 | MIT OR Apache-2.0 |
| ureq | 3.3.0 | MIT OR Apache-2.0 |
| url | 2.5.9 | MIT OR Apache-2.0 |
| urlencoding | 2.1.3 | MIT |
| utf-8 | 0.7.6 | MIT OR Apache-2.0 |
| utf8-zero | 0.8.1 | MIT OR Apache-2.0 |
| utf8_iter | 1.0.4 | Apache-2.0 OR MIT |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT |
| uuid | 1.20.0 | Apache-2.0 OR MIT |
| vcpkg | 0.2.15 | MIT/Apache-2.0 |
| version_check | 0.9.5 | MIT/Apache-2.0 |
| vsimd | 0.8.0 | MIT |
| vtparse | 0.6.2 | MIT |
| walkdir | 2.5.0 | Unlicense/MIT |
| want | 0.3.1 | MIT |
| wayland-backend | 0.3.12 | MIT |
| wayland-client | 0.31.12 | MIT |
| wayland-protocols-wlr | 0.3.10 | MIT |
| wayland-protocols | 0.32.10 | MIT |
| wayland-scanner | 0.31.11 | MIT |
| wayland-sys | 0.31.8 | MIT |
| web-time | 1.1.0 | MIT OR Apache-2.0 |
| webbrowser | 1.2.4 | MIT OR Apache-2.0 |
| webpki-root-certs | 1.0.10 | CDLA-Permissive-2.0 |
| webpki-roots | 1.0.10 | CDLA-Permissive-2.0 |
| weezl | 0.1.12 | MIT OR Apache-2.0 |
| which | 8.0.0 | MIT |
| whoami | 1.6.1 | Apache-2.0 OR BSL-1.0 OR MIT |
| widestring | 1.2.1 | MIT OR Apache-2.0 |
| wildcard | 0.3.0 | Apache-2.0 |
| wildmatch | 2.6.1 | MIT |
| windows-core | 0.58.0 | MIT OR Apache-2.0 |
| windows-implement | 0.58.0 | MIT OR Apache-2.0 |
| windows-interface | 0.58.0 | MIT OR Apache-2.0 |
| windows-result | 0.2.0 | MIT OR Apache-2.0 |
| windows-strings | 0.1.0 | MIT OR Apache-2.0 |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 |
| windows | 0.58.0 | MIT OR Apache-2.0 |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 |
| winnow | 0.7.14 | MIT |
| winnow | 1.0.4 | MIT |
| wl-clipboard-rs | 0.9.3 | MIT/Apache-2.0 |
| writeable | 0.6.2 | Unicode-3.0 |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 |
| x11rb | 0.13.2 | MIT OR Apache-2.0 |
| x25519-dalek | 2.0.1 | BSD-3-Clause |
| x509-parser | 0.18.1 | MIT OR Apache-2.0 |
| xdg-home | 1.3.0 | MIT |
| xmlparser | 0.13.6 | MIT/Apache-2.0 |
| yasna | 0.6.0 | MIT OR Apache-2.0 |
| yoke-derive | 0.8.2 | Unicode-3.0 |
| yoke | 0.8.2 | Unicode-3.0 |
| zbus | 4.4.0 | MIT |
| zbus_macros | 4.4.0 | MIT |
| zbus_names | 3.0.0 | MIT |
| zerocopy | 0.8.37 | BSD-2-Clause OR Apache-2.0 OR MIT |
| zerofrom-derive | 0.1.6 | Unicode-3.0 |
| zerofrom | 0.1.6 | Unicode-3.0 |
| zeroize | 1.8.2 | Apache-2.0 OR MIT |
| zeroize_derive | 1.4.3 | Apache-2.0 OR MIT |
| zerotrie | 0.2.4 | Unicode-3.0 |
| zerovec-derive | 0.11.3 | Unicode-3.0 |
| zerovec | 0.11.6 | Unicode-3.0 |
| zip | 9.0.5 | MIT |
| zlib-rs | 0.5.5 | Zlib |
| zlib-rs | 0.6.3 | Zlib |
| zmij | 1.0.19 | MIT |
| zopfli | 0.8.3 | Apache-2.0 |
| zstd-safe | 7.2.4 | MIT OR Apache-2.0 |
| zstd-safe | 8.2.0 | BSD-3-Clause |
| zstd-sys | 2.2.0+zstd.1.6.0 | BSD-3-Clause AND BSD-2-Clause |
| zstd | 0.13.3 | MIT |
| zstd | 0.14.3 | BSD-3-Clause |
| zune-core | 0.5.1 | MIT OR Apache-2.0 OR Zlib |
| zune-jpeg | 0.5.12 | MIT OR Apache-2.0 OR Zlib |
| zvariant | 4.2.0 | MIT |
| zvariant_derive | 4.2.0 | MIT |
| zvariant_utils | 2.1.0 | MIT |
