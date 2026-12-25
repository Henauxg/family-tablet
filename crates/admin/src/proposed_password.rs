//! A password drawn at random, easy to read and to type: `Tambour-Cerise-Nuage-Lilas-Pont-47`.

/// 7,776 French words of 4 to 8 letters, without accents: about 13 bits each. The list is Tango's,
/// made for Tails (<https://github.com/chmduquesne/diceware-fr/tree/master/tails>, CC0), where
/// words from the author's longer list replace the sad and the rude ones.
const WORDS: &str = include_str!("proposed_password_words.txt");
const DRAWN_WORDS: usize = 5;
const SEPARATOR: char = '-';

/// Returns `None` when the browser gives no randomness.
pub fn propose() -> Option<String> {
    draw(random_number)
}

fn draw(mut random: impl FnMut() -> Option<u32>) -> Option<String> {
    let words: Vec<&str> = WORDS.lines().collect();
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
    fn the_list_has_as_many_words_as_the_strength_needs() {
        let words: HashSet<&str> = WORDS.lines().collect();
        assert_eq!(words.len(), 7_776);
        assert_eq!(WORDS.lines().count(), words.len(), "a word is there twice");
        for word in words {
            let is_easy = word.bytes().all(|letter| letter.is_ascii_lowercase());
            assert!(is_easy && (4..=8).contains(&word.len()), "{word}");
        }
    }

    #[test]
    fn a_proposed_password_follows_the_rules() {
        let shortest = WORDS.lines().position(|word| word.len() == 4).unwrap();
        let mut numbers = [shortest, shortest, shortest, shortest, shortest, 7].into_iter();
        let password = draw(|| numbers.next().and_then(|number| u32::try_from(number).ok()));
        let password = password.unwrap();
        assert!(password.ends_with("-07"), "{password}");
        assert!(NewPassword::try_new(password).is_ok());
    }

    #[test]
    fn no_number_is_more_likely() {
        // The numbers from 4,294,967,200 on would make 0 to 95 more likely.
        let mut numbers = [u32::MAX, 4_294_967_200, 4_294_967_199].into_iter();
        assert_eq!(below(100, &mut || numbers.next()), Some(99));
        assert_eq!(below(100, &mut || None), None);
    }
}
