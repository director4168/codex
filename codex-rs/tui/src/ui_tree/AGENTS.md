<!-- Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained. -->

对于对象形态（object-shaped）的用户界面（UI）树类型，请在 `decode.rs` 中将 `#[serde(remote = "Self")]` 与
`impl_object_serde!` 配合使用。始终通过 `Deserialize` 特征（trait）进行解码（decode）。
只有守卫（guard）可以调用固有方法（inherent method）`Type::deserialize`，该方法接受位置数组（positional arrays）。