use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

/// Bengali stemmer removing common inflectional suffixes.
#[derive(Clone, Debug, Default)]
pub struct BengaliStemFilter;

impl BengaliStemFilter {
    pub fn new() -> Self {
        Self
    }
}

impl TokenFilter for BengaliStemFilter {
    fn filter<'a>(&self, token: &mut Token<'a>) -> (bool, Option<Vec<Token<'a>>>) {
        let text = token.term.as_ref();
        let char_count = text.chars().count();
        if char_count < 4 {
            return (false, None);
        }

        let stemmed = stem_bengali(text, char_count);
        if stemmed != text {
            token.term = Cow::Owned(stemmed);
        }
        (false, None)
    }
}

fn stem_bengali(word: &str, len: usize) -> String {
    let chars: Vec<char> = word.chars().collect();

    // 3-char suffixes
    if len > 5 {
        let suffix3: String = chars[len - 3..].iter().collect();
        match suffix3.as_str() {
            "গুলি" | "গুলো" | "দের" | "েরা" => {
                return chars[..len - 3].iter().collect();
            }
            _ => {}
        }
    }

    // 2-char suffixes
    if len > 4 {
        let suffix2: String = chars[len - 2..].iter().collect();
        match suffix2.as_str() {
            "রা" | "ের" | "কে" | "তে" | "তা" | "নি" | "ছে" | "য়া" | "লো" | "লে" | "লা" | "িত" =>
            {
                return chars[..len - 2].iter().collect();
            }
            _ => {}
        }
    }

    // 1-char suffixes
    if len > 3 {
        let last = chars[len - 1];
        match last {
            'ে' | 'ি' | 'া' | 'ো' | 'ং' | 'র' => {
                return chars[..len - 1].iter().collect();
            }
            _ => {}
        }
        // য় is two codepoints (য + ়)
        if len > 4 && chars[len - 2] == 'য' && chars[len - 1] == '়' {
            return chars[..len - 2].iter().collect();
        }
    }

    word.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stem_plural() {
        let filter = BengaliStemFilter::new();
        let mut token = Token {
            term: Cow::Borrowed("ছেলেদের"),
            start_offset: 0,
            end_offset: 21,
            position: 0,
        };
        let (deleted, _) = filter.filter(&mut token);
        assert!(!deleted);
        assert!(token.term.as_ref().len() < "ছেলেদের".len());
    }
}
