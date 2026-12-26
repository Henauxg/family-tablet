//! A password drawn at random, easy to read and to type: `Tambour-Cerise-Nuage-Lilas-Pont-47`.

use family_tablet_model::Language;

/// 7,776 French words of 4 to 8 letters, without accents: about 13 bits each. The list is Tango's,
/// made for Tails (<https://github.com/chmduquesne/diceware-fr/tree/master/tails>, CC0), where
/// words from the author's longer list replace the sad and the rude ones.
const FRENCH_WORDS: &str = include_str!("proposed_password_words_french.txt");
/// 7,776 English words of 3 to 9 letters, a few with a hyphen: the large list of the Electronic
/// Frontier Foundation (<https://www.eff.org/files/2016/07/18/eff_large_wordlist.txt>, CC BY 4.0).
const ENGLISH_WORDS: &str = include_str!("proposed_password_words_english.txt");
const DRAWN_WORDS: usize = 5;
const SEPARATOR: char = '-';

/// Returns `None` when the browser gives no randomness.
pub fn propose(language: Language) -> Option<String> {
    draw(words(language), random_number)
}

fn words(language: Language) -> &'static str {
    match language {
        Language::French => FRENCH_WORDS,
        Language::English | Language::German | Language::Spanish | Language::Italian => {
            ENGLISH_WORDS
        }
    }
}

fn draw(words: &str, mut random: impl FnMut() -> Option<u32>) -> Option<String> {
    let words: Vec<&str> = words.lines().collect();
    let count = u32::try_from(words.len()).ok()?;
    let mut password = String::new();
    for _ in 0..DRAWN_WORDS {
        let index = below(count, &mut random)?;
        let mut letters = words.get(usize::try_from(index).ok()?)?.chars();
        password.extend(letters.next()?.to_uppercase());
        password.extend(letters);
        password.push(SEPARATOR);
    }
    let number = below(100, &mut random)?;
    Some(format!("{password}{number:02}"))
}

/// A number below `limit`, where each one is as likely as the others.
fn below(limit: u32, random: &mut impl FnMut() -> Option<u32>) -> Option<u32> {
    let fair_end = u32::MAX - u32::MAX % limit;
    loop {
        let number = random()?;
        if number < fair_end {
            return Some(number % limit);
        }
    }
}

fn random_number() -> Option<u32> {
    let mut bytes = [0; 4];
    let crypto = web_sys::window()?.crypto().ok()?;
    crypto.get_random_values_with_u8_array(&mut bytes).ok()?;
    Some(u32::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use family_tablet_model::NewPassword;
    use std::collections::HashSet;

    #[test]
    fn the_lists_have_as_many_words_as_the_strength_needs() {
        for (list, lengths, others) in [(FRENCH_WORDS, 4..=8, ""), (ENGLISH_WORDS, 3..=9, "-")] {
            let words: HashSet<&str> = list.lines().collect();
            assert_eq!(words.len(), 7_776);
            assert_eq!(list.lines().count(), words.len(), "a word is there twice");
            for word in words {
                let is_easy = |letter: char| letter.is_ascii_lowercase() || others.contains(letter);
                assert!(word.chars().all(is_easy), "{word}");
                assert!(lengths.contains(&word.len()), "{word}");
            }
        }
    }

    #[test]
    fn a_proposed_password_follows_the_rules() {
        for language in Language::ALL {
            let list = words(language);
            let lengths = list.lines().map(str::len);
            let (shortest, _) = lengths
                .enumerate()
                .min_by_key(|(_, length)| *length)
                .unwrap();
            let mut numbers = [shortest, shortest, shortest, shortest, shortest, 7].into_iter();
            let password = draw(list, || {
                numbers.next().and_then(|number| u32::try_from(number).ok())
            });
            let password = password.unwrap();
            assert!(password.ends_with("-07"), "{password}");
            assert!(NewPassword::try_new(password).is_ok());
        }
    }

    #[test]
    fn no_number_is_more_likely() {
        // The numbers from 4,294,967,200 on would make 0 to 95 more likely.
        let mut numbers = [u32::MAX, 4_294_967_200, 4_294_967_199].into_iter();
        assert_eq!(below(100, &mut || numbers.next()), Some(99));
        assert_eq!(below(100, &mut || None), None);
    }
}
