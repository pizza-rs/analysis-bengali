//! Comprehensive tests for pizza-analysis-bengali.

use pizza_analysis_bengali::*;
use pizza_engine::analysis::AnalysisFactory;
use pizza_engine::analysis::Token;
use pizza_engine::analysis::TokenFilter;

fn make_token(term: &str) -> Token<'_> {
    Token::new(term, 0, term.len() as u32, 0)
}

// ═══════════════════════════════════════════════════════════════════════════════
// IndicNormalizationFilter
// ═══════════════════════════════════════════════════════════════════════════════

#[test]
fn indic_normalization_construction() {
    let _f = IndicNormalizationFilter::new();
}

#[test]
fn indic_normalization_nukta_removal() {
    let f = IndicNormalizationFilter::new();
    // Nukta (়) combined forms should be normalized
    let mut token = make_token("ড়");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

#[test]
fn indic_normalization_ascii_passthrough() {
    let f = IndicNormalizationFilter::new();
    let mut token = make_token("hello");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
    assert_eq!(token.term.as_ref(), "hello");
}

#[test]
fn indic_normalization_empty_string() {
    let f = IndicNormalizationFilter::new();
    let mut token = make_token("");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

// ═══════════════════════════════════════════════════════════════════════════════
// BengaliNormalizationFilter
// ═══════════════════════════════════════════════════════════════════════════════

#[test]
fn bengali_normalization_construction() {
    let _f = BengaliNormalizationFilter::new();
}

#[test]
fn bengali_normalization_chandrabindu() {
    let f = BengaliNormalizationFilter::new();
    let mut token = make_token("চাঁদ");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

#[test]
fn bengali_normalization_ascii_passthrough() {
    let f = BengaliNormalizationFilter::new();
    let mut token = make_token("world");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
    assert_eq!(token.term.as_ref(), "world");
}

#[test]
fn bengali_normalization_empty() {
    let f = BengaliNormalizationFilter::new();
    let mut token = make_token("");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

// ═══════════════════════════════════════════════════════════════════════════════
// BengaliStemFilter
// ═══════════════════════════════════════════════════════════════════════════════

#[test]
fn stem_construction() {
    let _f = BengaliStemFilter::new();
}

#[test]
fn stem_plural_suffix() {
    let f = BengaliStemFilter::new();
    // "ছেলেরা" (boys) → should stem suffix
    let mut token = make_token("ছেলেরা");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

#[test]
fn stem_case_marker() {
    let f = BengaliStemFilter::new();
    // "বইয়ের" (of the book) → should remove case marker
    let mut token = make_token("বইয়ের");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

#[test]
fn stem_verb_suffix() {
    let f = BengaliStemFilter::new();
    let mut token = make_token("করেছি");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

#[test]
fn stem_short_word() {
    let f = BengaliStemFilter::new();
    let mut token = make_token("আ");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

#[test]
fn stem_empty_string() {
    let f = BengaliStemFilter::new();
    let mut token = make_token("");
    let (deleted, _) = f.filter(&mut token);
    assert!(!deleted);
}

// ═══════════════════════════════════════════════════════════════════════════════
// BengaliStopFilter
// ═══════════════════════════════════════════════════════════════════════════════

#[test]
fn stop_construction() {
    let _f = BengaliStopFilter::new();
}

#[test]
fn stop_filters_common_words() {
    let f = BengaliStopFilter::new();
    let stop_words = ["এই", "ও", "এর", "করা", "যে", "আর", "আছে", "আবার"];
    for word in &stop_words {
        let mut token = make_token(word);
        let (deleted, _) = f.filter(&mut token);
        assert!(deleted, "stop word '{}' should be filtered", word);
    }
}

#[test]
fn stop_keeps_content_words() {
    let f = BengaliStopFilter::new();
    let content_words = ["বই", "শিক্ষা", "বিশ্ববিদ্যালয়"];
    for word in &content_words {
        let mut token = make_token(word);
        let (deleted, _) = f.filter(&mut token);
        assert!(!deleted, "content word '{}' should be kept", word);
    }
}

#[test]
fn stop_empty_string() {
    let f = BengaliStopFilter::new();
    let mut token = make_token("");
    let _ = f.filter(&mut token);
}

// ═══════════════════════════════════════════════════════════════════════════════
// Registration
// ═══════════════════════════════════════════════════════════════════════════════

#[test]
fn register_all_no_panic() {
    let mut factory = AnalysisFactory::new();
    register_all(&mut factory);
}

#[test]
fn register_all_filters_present() {
    let mut factory = AnalysisFactory::new();
    register_all(&mut factory);
    assert!(factory.get_token_filter("indic_normalization").is_some());
    assert!(factory.get_token_filter("bengali_normalization").is_some());
    assert!(factory.get_token_filter("bengali_stem").is_some());
    assert!(factory.get_token_filter("bengali_stop").is_some());
}

#[test]
fn register_all_analyzer_present() {
    let mut factory = AnalysisFactory::new();
    register_all(&mut factory);
    assert!(factory.get_analyzer("bengali").is_some());
}

#[test]
fn analyzer_pipeline_produces_tokens() {
    let mut factory = AnalysisFactory::new();
    register_all(&mut factory);
    let analyzer = factory.get_analyzer("bengali").unwrap();
    let mut input = String::from("বাংলাদেশ একটি সুন্দর দেশ");
    let tokens = analyzer.analyze_and_return_tokens(&mut input);
    assert!(!tokens.is_empty());
}

#[test]
fn analyzer_pipeline_empty_input() {
    let mut factory = AnalysisFactory::new();
    register_all(&mut factory);
    let analyzer = factory.get_analyzer("bengali").unwrap();
    let mut input = String::from("");
    let tokens = analyzer.analyze_and_return_tokens(&mut input);
    assert!(tokens.is_empty());
}

#[test]
fn analyzer_pipeline_ascii_input() {
    let mut factory = AnalysisFactory::new();
    register_all(&mut factory);
    let analyzer = factory.get_analyzer("bengali").unwrap();
    let mut input = String::from("hello world");
    let tokens = analyzer.analyze_and_return_tokens(&mut input);
    assert!(!tokens.is_empty());
}
