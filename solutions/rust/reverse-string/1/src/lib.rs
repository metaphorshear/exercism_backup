#[cfg(feature = "grapheme")]
extern crate unicode_segmentation;

#[cfg(feature = "grapheme")]
pub fn reverse(input: &str) -> String {
	use unicode_segmentation::UnicodeSegmentation;
	return UnicodeSegmentation::graphemes(input, true).rev().collect::<String>();
}

#[cfg(not(feature = "grapheme"))]
pub fn reverse(input: &str) -> String {
    return input.chars().rev().collect::<String>();
}
