# pizza-analysis-bengali

Bengali language analysis with Indic script normalization, Bengali-specific normalization, stemming, and stop words.

Part of the [Pizza](https://pizza.rs) search engine.

## Components

| Name | Type | Description |
|------|------|-------------|
| `indic_normalization` | Token Filter | Shared Indic normalization — nukta forms, zero-width characters |
| `bengali_normalization` | Token Filter | Bengali-specific character normalization |
| `bengali_stem` | Token Filter | Bengali light stemmer — removes common suffixes |
| `bengali_stop` | Token Filter | Bengali stop words filter (116 words) |
| `bengali` | Analyzer | Full pipeline: indic_normalization → bengali_normalization → stop → stem |

## Usage

### Built-in Analyzer

```json
{
  "analyzer": {
    "type": "bengali"
  }
}
```

### Custom Pipeline

```json
{
  "analyzer": {
    "type": "custom",
    "tokenizer": "standard",
    "filter": ["indic_normalization", "bengali_normalization", "bengali_stem", "bengali_stop"]
  }
}
```

## License

MIT — see [LICENSE](LICENSE).

## Related Crates

- [analysis-core](https://github.com/pizza-rs/analysis-core) — Core analysis components and pipeline
- [analysis-icu](https://github.com/pizza-rs/analysis-icu) — ICU Unicode normalization and tokenization
- [analysis-english](https://github.com/pizza-rs/analysis-english) — English analysis
- [analysis-all](https://github.com/pizza-rs/analysis-all) — Meta-crate registering all analyzers
