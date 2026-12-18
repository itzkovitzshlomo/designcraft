//! CHOTAM-specific Hebrew and Hebrew holy-book typography defaults.
//!
//! These presets are explicit paragraph overrides. They do not change DesignCraft's
//! document-wide defaults and therefore do not alter non-Hebrew documents.

use crate::attrs::{Align, CharAttrs, Composer, ParaAttrs, TextDirection};
use crate::styles::{ParagraphStyle, Styles};

/// Semantic role of a paragraph in a Hebrew book.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HebrewParagraphRole {
    /// Main running text, including the primary text of a sefer.
    #[default]
    Body,
    /// Body paragraph whose second line begins beneath the text after its first word.
    HangingFirstWord,
    /// Body paragraph whose second and later lines begin beneath the text after its first word.
    HangingFirstWordAll,
    /// Chapter, siman, or section heading.
    Heading,
    /// Commentary set alongside or below a primary text.
    Commentary,
    /// A distinguished source text (for example, Mechaber).
    Source,
    /// A secondary ruling or gloss (for example, Rema).
    Gloss,
    /// A section or chapter heading in an ordinary single-flow sefer.
    SectionHeading,
    /// A smaller heading within a chapter or siman.
    Subheading,
    /// A block quotation or cited source in the running text.
    Quote,
    /// A paragraph used for an opening dedication or introduction.
    Opening,
    /// A footnote paragraph.
    Footnote,
}

/// Return explicit paragraph overrides for Hebrew book composition.
///
/// Hebrew paragraphs must not rely on the application's generic LTR default.
/// World-Ready remains enabled so bidi ordering and combining-mark shaping are
/// handled by the composition engine. Hebrew hyphenation is disabled by default.
pub fn hebrew_paragraph_attrs(role: HebrewParagraphRole) -> ParaAttrs {
    let mut attrs = ParaAttrs {
        direction: Some(TextDirection::RightToLeft),
        world_ready: Some(true),
        composer: Some(Composer::Paragraph),
        hyphenate: Some(false),
        keep_first: Some(2),
        keep_last: Some(2),
        ..ParaAttrs::default()
    };

    match role {
        HebrewParagraphRole::Body
        | HebrewParagraphRole::Commentary
        | HebrewParagraphRole::Source
        | HebrewParagraphRole::Gloss => {
            attrs.align = Some(Align::FullyJustified);
        }
        HebrewParagraphRole::HangingFirstWord => {
            attrs.align = Some(Align::FullyJustified);
            attrs.indent_after_first_word = Some(true);
            attrs.indent_all_lines_after_first_word = Some(false);
        }
        HebrewParagraphRole::HangingFirstWordAll => {
            attrs.align = Some(Align::FullyJustified);
            attrs.indent_after_first_word = Some(true);
            attrs.indent_all_lines_after_first_word = Some(true);
        }
        HebrewParagraphRole::Heading | HebrewParagraphRole::SectionHeading => {
            attrs.align = Some(Align::Center);
            attrs.keep_with_next = Some(1);
            attrs.keep_lines_together = Some(true);
            attrs.space_before = Some(12.0);
            attrs.space_after = Some(8.0);
        }
        HebrewParagraphRole::Subheading => {
            attrs.align = Some(Align::Right);
            attrs.keep_with_next = Some(1);
            attrs.space_before = Some(8.0);
            attrs.space_after = Some(4.0);
        }
        HebrewParagraphRole::Quote => {
            attrs.left_indent = Some(18.0);
            attrs.right_indent = Some(18.0);
            attrs.space_before = Some(5.0);
            attrs.space_after = Some(5.0);
        }
        HebrewParagraphRole::Opening => {
            attrs.align = Some(Align::Center);
            attrs.keep_with_next = Some(1);
            attrs.keep_lines_together = Some(true);
            attrs.space_after = Some(12.0);
        }
        HebrewParagraphRole::Footnote => {
            attrs.align = Some(Align::FullyJustified);
            attrs.keep_first = Some(1);
            attrs.keep_last = Some(1);
        }
    }

    attrs
}

/// Character defaults for ordinary Torah-text documents.
pub fn hebrew_book_char_attrs() -> CharAttrs {
    CharAttrs {
        font_family: Some("Frank Ruhl CLM".into()),
        size: Some(11.0),
        ..CharAttrs::default()
    }
}

/// Install the standard reusable paragraph styles for a Hebrew sefer.
///
/// Existing styles with these names are preserved so a user can customize them
/// after installation without a later document setup silently overwriting them.
pub fn install_hebrew_book_styles(styles: &mut Styles) -> (Vec<String>, Vec<String>) {
    let definitions = [
        ("CHOTAM/גוף הטקסט", HebrewParagraphRole::Body),
        ("CHOTAM/חלון בשורה השנייה", HebrewParagraphRole::HangingFirstWord),
        ("CHOTAM/חלון מתמשך", HebrewParagraphRole::HangingFirstWordAll),
        ("CHOTAM/כותרת", HebrewParagraphRole::Heading),
        ("CHOTAM/מפרש", HebrewParagraphRole::Commentary),
        ("CHOTAM/מחבר", HebrewParagraphRole::Source),
        ("CHOTAM/רמ״א", HebrewParagraphRole::Gloss),
        ("CHOTAM/כותרת פרק", HebrewParagraphRole::SectionHeading),
        ("CHOTAM/כותרת משנה", HebrewParagraphRole::Subheading),
        ("CHOTAM/ציטוט", HebrewParagraphRole::Quote),
        ("CHOTAM/פתיחה", HebrewParagraphRole::Opening),
        ("CHOTAM/הערת שוליים", HebrewParagraphRole::Footnote),
    ];
    let mut created = Vec::new();
    let mut preserved = Vec::new();

    for (name, role) in definitions {
        if styles.paragraph.iter().any(|style| style.name == name) {
            preserved.push(name.to_string());
        } else {
            let mut chars = hebrew_book_char_attrs();
            chars.size = match role {
                HebrewParagraphRole::Heading | HebrewParagraphRole::SectionHeading => Some(14.0),
                HebrewParagraphRole::Subheading => Some(12.0),
                HebrewParagraphRole::Footnote => Some(9.0),
                _ => Some(11.0),
            };
            styles.paragraph.push(ParagraphStyle {
                name: name.to_string(),
                based_on: None,
                next_style: None,
                para: hebrew_paragraph_attrs(role),
                chars,
                shortcut: String::new(),
            });
            created.push(name.to_string());
        }
    }

    (created, preserved)
}


/// Standard footnote layout for an ordinary Hebrew sefer.
///
/// Measurements are stored in points (1 inch = 72 pt). The values are
/// intentionally centralized here so document creation and future import
/// normalization can share one profile without changing the editable options
/// on documents that already exist.
pub fn hebrew_footnote_options() -> crate::notes::FootnoteOptions {
    let mut options = crate::notes::FootnoteOptions::default();
    // Torah books conventionally use Hebrew-letter note references rather than Arabic digits.
    options.style = crate::attrs::NumberStyle::Hebrew;
    options.para_style = "CHOTAM/הערת שוליים".into();
    // In a two-column sefer, compose a separate note area at the bottom of each
    // text column. Do not merge both columns' notes into one full-width block.
    options.span_columns = false;
    options.space_before = 5.0 * 72.0 / 25.4; // 5 mm
    options.space_between = 1.5 * 72.0 / 25.4; // 1.5 mm
    options.rule.weight = 0.5;
    options.rule.width = 33.0; // 33 pt short separator rule; NoteRule::width is an absolute length
    options.rule.offset = 4.0;
    options
}

/// Detect Hebrew letters and combining marks without changing the source text.
///
/// This is intentionally a script-presence check, not a language classifier:
/// a Hebrew paragraph may also contain Latin words, digits, or punctuation.
pub fn contains_hebrew(text: &str) -> bool {
    text.chars().any(|ch| matches!(ch as u32, 0x0590..=0x05FF | 0xFB1D..=0xFB4F))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hebrew_body_is_explicitly_rtl_and_world_ready() {
        let attrs = hebrew_paragraph_attrs(HebrewParagraphRole::Body);
        assert_eq!(attrs.direction, Some(TextDirection::RightToLeft));
        assert_eq!(attrs.world_ready, Some(true));
        assert_eq!(attrs.composer, Some(Composer::Paragraph));
        assert_eq!(attrs.hyphenate, Some(false));
        assert_eq!(attrs.align, Some(Align::FullyJustified));
        // Keep at least two lines of a body paragraph together at either side of a column break.
        assert_eq!(attrs.keep_first, Some(2));
        assert_eq!(attrs.keep_last, Some(2));
    }

    #[test]
    fn hanging_first_word_role_enables_only_the_second_line() {
        let attrs = hebrew_paragraph_attrs(HebrewParagraphRole::HangingFirstWord);
        assert_eq!(attrs.direction, Some(TextDirection::RightToLeft));
        assert_eq!(attrs.align, Some(Align::FullyJustified));
        assert_eq!(attrs.indent_after_first_word, Some(true));
        assert_eq!(attrs.indent_all_lines_after_first_word, Some(false));
    }

    #[test]
    fn hanging_first_word_all_role_enables_all_following_lines() {
        let attrs = hebrew_paragraph_attrs(HebrewParagraphRole::HangingFirstWordAll);
        assert_eq!(attrs.indent_after_first_word, Some(true));
        assert_eq!(attrs.indent_all_lines_after_first_word, Some(true));
    }

    #[test]
    fn heading_is_kept_with_following_text() {
        let attrs = hebrew_paragraph_attrs(HebrewParagraphRole::Heading);
        assert_eq!(attrs.align, Some(Align::Center));
        assert_eq!(attrs.keep_with_next, Some(1));
        assert_eq!(attrs.keep_lines_together, Some(true));
        assert_eq!(attrs.direction, Some(TextDirection::RightToLeft));
    }

    #[test]
    fn commentary_and_source_are_rtl_justified() {
        for role in [HebrewParagraphRole::Commentary, HebrewParagraphRole::Source, HebrewParagraphRole::Gloss] {
            let attrs = hebrew_paragraph_attrs(role);
            assert_eq!(attrs.direction, Some(TextDirection::RightToLeft));
            assert_eq!(attrs.align, Some(Align::FullyJustified));
        }
    }

    #[test]
    fn hebrew_footnote_profile_uses_hebrew_numbering_and_note_style() {
        let options = hebrew_footnote_options();
        assert_eq!(options.style, crate::attrs::NumberStyle::Hebrew);
        assert_eq!(options.para_style, "CHOTAM/הערת שוליים");
        // Two-column Torah pages keep each column's footnotes below that same column.
        assert!(!options.span_columns);
        assert!((options.space_before - 5.0 * 72.0 / 25.4).abs() < 1e-9);
        assert!((options.space_between - 1.5 * 72.0 / 25.4).abs() < 1e-9);
        assert_eq!(options.rule.weight, 0.5);
        assert_eq!(options.rule.width, 33.0);
    }

    #[test]
    fn detects_hebrew_letters_and_niqqud_but_not_latin() {
        assert!(contains_hebrew("שלום"));
        assert!(contains_hebrew("בְּרֵאשִׁית"));
        assert!(!contains_hebrew("English 123"));
        assert!(contains_hebrew("English שלום"));
    }
}
