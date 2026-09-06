use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Bengali script normalization filter.
///
/// Normalizes various Bengali character forms for consistent indexing.
#[derive(Clone, Debug, Default)]
pub struct BengaliNormalizationFilter;

impl BengaliNormalizationFilter {
    pub fn new() -> Self {
        Self
    }
}

impl TokenFilter for BengaliNormalizationFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        let text = token.term.as_ref();
        let mut result = String::with_capacity(text.len());
        let mut changed = false;

        for c in text.chars() {
            let normalized = match c {
                // Chandrabindu → Anusvara
                '\u{0981}' => {
                    changed = true;
                    '\u{0982}'
                }
                // Visarga - keep
                // Nukta removal (normalize nukta-bearing chars)
                '\u{09DC}' => {
                    changed = true;
                    '\u{09A1}'
                } // ড়→ড
                '\u{09DD}' => {
                    changed = true;
                    '\u{09A2}'
                } // ঢ়→ঢ
                '\u{09DF}' => {
                    changed = true;
                    '\u{09AF}'
                } // য়→য
                _ => c,
            };
            result.push(normalized);
        }

        if changed {
            token.term = Cow::Owned(result);
        }
        (false, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bengali_normalization() {
        let filter = BengaliNormalizationFilter::new();
        let mut token = Token {
            term: Cow::Borrowed("বাড়ি"),
            start_offset: 0,
            end_offset: 12,
            position: 0,
        };
        let (deleted, _) = filter.filter(&mut token);
        assert!(!deleted);
        // ড় should be normalized to ড
        assert!(token.term.as_ref().contains('ড'));
    }
}
