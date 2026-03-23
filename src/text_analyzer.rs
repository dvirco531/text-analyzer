use std::collections::HashMap;
/// This text analyzer parse text
#[derive(Debug, Default)]
pub struct TextAnalyzer {
    words_frequency: HashMap<String, u32>,
}

impl TextAnalyzer {
    ///This function receives text and count and saves the frequency of each word
    pub fn text_parser(&mut self, text: String) {
        for word in text.split_whitespace() {
            *self.words_frequency.entry(String::from(word)).or_insert(0) += 1;
        }
    }
    pub fn frequency_check(&self, word: &str) -> u32 {
        self.words_frequency.get(word).copied().unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    const TEST_TEXT: &'static str = "app stuff taf app pap stuff taf app pap";
    use super::*;

    #[test]
    fn test_Frequency() {
        let mut analyzer = TextAnalyzer::default();
        analyzer.text_parser(TEST_TEXT.to_string());
        assert_eq!(0, analyzer.frequency_check("fluff"));

        assert_eq!(3, analyzer.frequency_check("app"));

        assert_eq!(2, analyzer.frequency_check("stuff"));

        assert_eq!(2, analyzer.frequency_check("pap"));
    }
}
