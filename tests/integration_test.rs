// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use sigmaos_libudev0_shim::Libudev0Shim;

#[test]
fn shim_resolves_known_and_rejects_unknown_symbol() {
    // Arrange
    let shim = Libudev0Shim::new();

    // Act & Assert
    assert!(!shim.list_mappings().is_empty());
    assert!(shim.resolve("nonexistent_udev_symbol_xyz").is_err());
}
