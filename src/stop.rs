//! Bengali stop words (from Lucene/Snowball project).

use alloc::borrow::Cow;
use alloc::vec::Vec;
use hashbrown::HashSet;
use once_cell::sync::Lazy;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Default Bengali stop words sourced from Apache Lucene.
static DEFAULT_STOP_WORDS: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    let words: &[&str] = &[
        "অনেক",
        "অন্য",
        "অবশ্য",
        "আগে",
        "আছে",
        "আজ",
        "আবার",
        "আমরা",
        "আমাদের",
        "আর",
        "ই",
        "উত্তর",
        "উপর",
        "উপরে",
        "এ",
        "এই",
        "এক্",
        "এখন",
        "এত",
        "এব",
        "এমন",
        "এমনি",
        "এর",
        "এস",
        "এসে",
        "ও",
        "ওই",
        "কমনে",
        "করা",
        "করে",
        "কাছে",
        "কাজ",
        "কাজে",
        "কারণ",
        "কি",
        "কিছু",
        "কে",
        "কেউ",
        "কেখা",
        "কেন",
        "কোটি",
        "কোনো",
        "কয়েক",
        "খুব",
        "গিয়ে",
        "গেল",
        "চার",
        "চালু",
        "চেষ্টা",
        "ছিল",
        "জানা",
        "জ্নজন",
        "টি",
        "তখন",
        "তবে",
        "তা",
        "তাই",
        "তো",
        "থাকা",
        "থেকে",
        "দিন",
        "দু",
        "দুই",
        "দেওয়া",
        "ধামার",
        "নতুন",
        "না",
        "নাগাদ",
        "নিয়ে",
        "নেওয়া",
        "নয়",
        "পর",
        "পরে",
        "পাচ",
        "পি",
        "পেয়্র্",
        "প্রতি",
        "প্রথম",
        "প্রযন্ত",
        "প্রাথমিক",
        "প্রায়",
        "বক্তব্য",
        "বন",
        "বলা",
        "বলে",
        "বলেন",
        "বহু",
        "বা",
        "বি",
        "বিভিন্ন",
        "বেশ",
        "বেশি",
        "মতো",
        "মধ্যে",
        "মনে",
        "যখন",
        "যদি",
        "যা",
        "যাওয়া",
        "যে",
        "র",
        "রকম",
        "লক্ষ",
        "শুধু",
        "শুরু",
        "সঙ্গে",
        "সব",
        "সহ",
        "সাধারণ",
        "সামনে",
        "সি",
        "সে",
        "সেই",
        "হতে",
        "হাজার",
        "হয়",
    ];
    words.iter().copied().collect()
});

/// Removes Bengali stop words from the token stream.
#[derive(Clone, Debug)]
pub struct BengaliStopFilter {
    stop_words: HashSet<String>,
}

impl Default for BengaliStopFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl BengaliStopFilter {
    pub fn new() -> Self {
        Self {
            stop_words: DEFAULT_STOP_WORDS.iter().map(|s| s.to_string()).collect(),
        }
    }

    pub fn with_words(words: &[&str]) -> Self {
        Self {
            stop_words: words.iter().map(|s| s.to_string()).collect(),
        }
    }
}

impl TokenFilter for BengaliStopFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        let term = token.term.as_ref();
        if self.stop_words.contains(term) {
            return (true, None);
        }
        (false, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stop_word_count() {
        assert!(DEFAULT_STOP_WORDS.len() >= 116);
    }

    #[test]
    fn test_filters_stop_word() {
        let f = BengaliStopFilter::new();
        let word = DEFAULT_STOP_WORDS.iter().next().unwrap();
        let mut token = Token::new(word, 0, word.len() as u32, 0);
        let (deleted, _) = f.filter(&mut token);
        assert!(deleted);
    }

    #[test]
    fn test_passes_non_stop_word() {
        let f = BengaliStopFilter::new();
        let mut token = Token::new("xyzzy_not_a_stop_word", 0, 21, 0);
        let (deleted, _) = f.filter(&mut token);
        assert!(!deleted);
    }

    #[test]
    fn test_custom_words() {
        let f = BengaliStopFilter::with_words(&["custom", "words"]);
        let mut token = Token::new("custom", 0, 6, 0);
        let (deleted, _) = f.filter(&mut token);
        assert!(deleted);
    }
}
