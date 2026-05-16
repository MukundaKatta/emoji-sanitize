use emoji_sanitize::{is_emoji, strip_all_emoji, strip_modifiers};

#[test]
fn strip_zwj_family_sequence() {
    let s = "Hi \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}!";
    assert_eq!(strip_modifiers(s), "Hi \u{1F468}\u{1F469}\u{1F467}!");
}

#[test]
fn strip_variation_selector() {
    // Heart with VS16 (emoji presentation) → drop VS16, keep heart.
    let s = "I \u{2764}\u{FE0F} you";
    assert_eq!(strip_modifiers(s), "I \u{2764} you");
}

#[test]
fn strip_skin_tone() {
    let s = "wave \u{1F44B}\u{1F3FB}";
    assert_eq!(strip_modifiers(s), "wave \u{1F44B}");
}

#[test]
fn strip_all_emoji_keeps_text() {
    let s = "Hi \u{1F600} world";
    assert_eq!(strip_all_emoji(s), "Hi  world");
}

#[test]
fn passes_pure_text() {
    let s = "no emoji here";
    assert_eq!(strip_modifiers(s), s);
    assert_eq!(strip_all_emoji(s), s);
}

#[test]
fn detects_misc_emoji() {
    assert!(is_emoji('\u{1F600}'));
    assert!(is_emoji('\u{2600}'));
    assert!(!is_emoji('a'));
}
