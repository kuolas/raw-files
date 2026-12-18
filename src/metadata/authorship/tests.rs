// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn the_empty_authorship_has_no_value() {
    let authorship = Authorship::default();
    assert_eq!(authorship.artist(), None);
    assert_eq!(authorship.copyright(), None);
    assert_eq!(authorship.photographer(), None);
    assert_eq!(authorship.editor(), None);
    assert_eq!(authorship.title(), None);
    assert_eq!(authorship.description(), None);
    assert_eq!(authorship.comment(), None);
}

#[test]
fn each_setter_sets_its_own_value_as_given() {
    let authorship = Authorship::default()
        .with_artist(" Berthe Morisot ")
        .with_copyright("Copyright Berthe Morisot")
        .with_photographer("Édouard Manet")
        .with_editor("Edgar Degas")
        .with_title("Le Berceau")
        .with_description("A mother\nwatching her child")
        .with_comment("SONY DSC");
    // Stored as given: neither trimmed nor refused as a placeholder.
    assert_eq!(authorship.artist(), Some(" Berthe Morisot "));
    assert_eq!(authorship.copyright(), Some("Copyright Berthe Morisot"));
    assert_eq!(authorship.photographer(), Some("Édouard Manet"));
    assert_eq!(authorship.editor(), Some("Edgar Degas"));
    assert_eq!(authorship.title(), Some("Le Berceau"));
    assert_eq!(
        authorship.description(),
        Some("A mother\nwatching her child")
    );
    assert_eq!(authorship.comment(), Some("SONY DSC"));
}

#[test]
fn a_setter_replaces_the_value_set_before() {
    let authorship = Authorship::default()
        .with_artist("Claude Monet")
        .with_artist("Camille Pissarro");
    assert_eq!(authorship.artist(), Some("Camille Pissarro"));
}
