// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! One strategy-name search syntax shared by Strategies, Orders, Analytics and the Report.
//!
//! Grammar: terms are separated by `,` (OR); the words inside a term are separated by whitespace
//! (AND); a word written `!word` excludes every name containing it, whatever term it sits in.
//! Words support `?` (one character) and `*` (zero or more). Within a bracketed tag, neither
//! consumes a bracket. Prefix a wildcard with a backslash to search for it literally.
//! Matching is Unicode caseless containment. The module is GPUI-free and rusqlite-free so the
//! UI tree filters rows with the same parser the SQL function `mt_strategy_name_match` calls —
//! parity between the windows holds by construction, not by a second implementation.

use std::cell::OnceCell;
use unicode_casefold::UnicodeCaseFold;

mod word;
use word::Word;

/// Fold text for locale-independent Unicode caseless matching.
///
/// Full folding may expand one character into several, such as `ß` into `ss`, which ordinary
/// lowercasing does not do.
///
/// Args:
///     text: Strategy name or query word to normalize.
///
/// Returns:
///     Full non-Turkic Unicode case-folded text.
pub fn fold(text: &str) -> String {
    text.case_fold().collect()
}

/// A parsed strategy-name query: OR of AND-terms, minus global exclusions.
///
/// Every stored word is already folded, deduplicated and non-empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StrategyQuery {
    any_of: Vec<Vec<Word>>,
    none_of: Vec<Word>,
}

impl StrategyQuery {
    /// Upper bound on words (positive and excluded, in reading order) a query keeps.
    pub const MAX_WORDS: usize = 64;

    /// Parse user text into a query; never fails.
    ///
    /// A bare `!` token negates the next token of the same term; a trailing or lone `!` is
    /// ignored. Only one leading `!` is stripped, so `!!x` excludes `!x`. A term with no positive
    /// word is dropped from the OR list while its exclusions stay global. Only words actually
    /// stored count toward [`Self::MAX_WORDS`] (a repeat within its bucket is free); words beyond
    /// the cap are dropped. NUL separates words like whitespace, since SQL literals cannot carry
    /// it.
    ///
    /// Args:
    ///     text: Raw text from a search field or mask.
    ///
    /// Returns:
    ///     The parsed query; empty when the text carries no word.
    pub fn parse(text: &str) -> Self {
        let mut query = Self::default();
        let mut words = 0usize;
        for term in text.split(',') {
            let mut positives = Vec::new();
            let mut negate_next = false;
            let tokens = term
                .split(|c: char| c.is_whitespace() || c == '\0')
                .filter(|t| !t.is_empty());
            for token in tokens {
                let (negated, word) = if negate_next {
                    negate_next = false;
                    (true, token)
                } else if token == "!" {
                    negate_next = true;
                    continue;
                } else if let Some(rest) = token.strip_prefix('!') {
                    (true, rest)
                } else {
                    (false, token)
                };
                if words >= Self::MAX_WORDS {
                    continue;
                }
                let word = Word::parse(word);
                let bucket = if negated {
                    &mut query.none_of
                } else {
                    &mut positives
                };
                if !bucket.contains(&word) {
                    bucket.push(word);
                    words += 1;
                }
            }
            if !positives.is_empty() && !query.any_of.contains(&positives) {
                query.any_of.push(positives);
            }
        }
        query
    }

    /// Whether the query selects everything, so callers emit no predicate.
    ///
    /// Returns:
    ///     True when it holds neither a term nor an exclusion.
    pub fn is_empty(&self) -> bool {
        self.any_of.is_empty() && self.none_of.is_empty()
    }

    /// Whether the query holds at least one positive term.
    ///
    /// SQL callers pick their predicate shape by it: with a positive term only named strategies can
    /// match, while an exclusion-only query means "everything except", so rows without strategy
    /// metadata must survive it.
    ///
    /// Returns:
    ///     True when the OR list is non-empty.
    pub fn has_positive(&self) -> bool {
        !self.any_of.is_empty()
    }

    /// Whether a raw strategy name satisfies the query.
    ///
    /// Args:
    ///     name: Strategy name as stored.
    ///
    /// Returns:
    ///     True when the name matches.
    pub fn matches(&self, name: &str) -> bool {
        let folded = OnceCell::new();
        self.matches_by(|word| word.matches(name, || folded.get_or_init(|| fold(name))))
    }

    /// Whether an already folded strategy name satisfies the query.
    ///
    /// Wildcards count characters in the supplied folded text. Use [`Self::matches`] for
    /// original character widths when folding expands a character.
    ///
    /// Args:
    ///     folded_name: Name passed through [`fold`].
    ///
    /// Returns:
    ///     True when any term has all its words contained and no exclusion is contained.
    pub fn matches_folded(&self, folded_name: &str) -> bool {
        self.matches_by(|word| word.matches(folded_name, || folded_name))
    }

    /// Exclusions apply across all alternatives, including exclusion-only queries.
    fn matches_by(&self, hit: impl Fn(&Word) -> bool) -> bool {
        (self.any_of.is_empty() || self.any_of.iter().any(|term| term.iter().all(&hit)))
            && !self.none_of.iter().any(hit)
    }

    /// Turn a strategy name into query text that finds that name.
    ///
    /// Escape wildcards and backslashes, replace commas and strip leading `!`s so the syntax never
    /// reinterprets the name; the result is the AND of the name's words.
    ///
    /// Args:
    ///     name: Strategy name, as for Find All by Name.
    ///
    /// Returns:
    ///     Query text whose parse matches `name`; empty when the name has no words (only `!`,
    ///     commas, whitespace), which callers treat as nothing to search for.
    pub fn phrase_for_name(name: &str) -> String {
        name.replace(',', " ")
            .replace('\\', r"\\")
            .replace('*', r"\*")
            .replace('?', r"\?")
            .split_whitespace()
            .map(|word| word.trim_start_matches('!'))
            .filter(|word| !word.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[cfg(test)]
mod tests;
