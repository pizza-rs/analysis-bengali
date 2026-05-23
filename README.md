<div align="center">

# 🇧🇩 pizza-analysis-bengali

**Bengali text analysis plugin for [INFINI Pizza](https://pizza.rs)**

[![Crate](https://img.shields.io/badge/crate-pizza--analysis--bengali-blue)](https://github.com/pizza-rs/analysis-bengali)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

</div>

---

## Overview

Bengali/Bangla language analysis with Indic script normalization, Bengali-specific
character normalization, light stemming, and stop words.

## Components

| Type | Name | Description |
|:-----|:-----|:------------|
| TokenFilter | `indic_normalization` | Normalize Indic script diacritics and composites |
| TokenFilter | `bengali_normalization` | Bengali-specific character equivalences |
| TokenFilter | `bengali_stem` | Light suffix stemmer for Bengali |
| TokenFilter | `bengali_stop` | Bengali stop words (116 entries) |
| Analyzer | `bengali` | Full pipeline: lowercase → indic_norm → bengali_norm → stem → stop |

### Normalization

- **Indic normalization**: Handles Nukta composites, canonical equivalents across Indic scripts
- **Bengali normalization**: Normalizes variant Bengali characters (e.g., ড়→ড, র→র)

## Example

```rust
use pizza_engine::analysis::AnalysisFactory;

let mut factory = AnalysisFactory::new();
pizza_analysis_bengali::register_all(&mut factory);

let analyzer = factory.get_analyzer("bengali").unwrap();
```

## Installation

```toml
[dependencies]
pizza-analysis-bengali = "0.1"
```

Or via `pizza-analysis-all`:

```toml
[dependencies]
pizza-analysis-all = { version = "0.1", features = ["bengali"] }
```

## License

MIT

---

<div align="center">
<sub>Part of the <a href="https://pizza.rs">INFINI Pizza</a> ecosystem</sub>
</div>
