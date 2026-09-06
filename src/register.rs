use alloc::boxed::Box;
use alloc::vec;
use pizza_engine::analysis::AnalysisFactory;
use pizza_engine::analysis::Analyzer;
use pizza_engine::analysis::StandardTokenizer;
use pizza_engine::analysis::TokenFilter;

use crate::indic::IndicNormalizationFilter;
use crate::normalization::BengaliNormalizationFilter;
use crate::stem::BengaliStemFilter;
use crate::stop::BengaliStopFilter;

pub fn register_all(factory: &mut AnalysisFactory) {
    factory.register_token_filter(
        "indic_normalization",
        Box::new(IndicNormalizationFilter::new()),
    );
    factory.register_token_filter(
        "bengali_normalization",
        Box::new(BengaliNormalizationFilter::new()),
    );
    factory.register_token_filter("bengali_stem", Box::new(BengaliStemFilter::new()));
    factory.register_token_filter("bengali_stop", Box::new(BengaliStopFilter::new()));

    let filters: Vec<Box<dyn TokenFilter>> = vec![
        Box::new(IndicNormalizationFilter::new()),
        Box::new(BengaliNormalizationFilter::new()),
        Box::new(BengaliStopFilter::new()),
        Box::new(BengaliStemFilter::new()),
    ];

    factory.register_analyzer(
        "bengali",
        Analyzer::new(vec![], Box::new(StandardTokenizer::new()), filters),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_all_no_panic() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
    }

    #[test]
    fn test_filters_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory.get_token_filter("bengali_normalization").is_some());
        assert!(factory.get_token_filter("bengali_stem").is_some());
        assert!(factory.get_token_filter("bengali_stop").is_some());
    }

    #[test]
    fn test_analyzer_registered() {
        let mut factory = AnalysisFactory::new();
        register_all(&mut factory);
        assert!(factory.get_analyzer("bengali").is_some());
    }
}
