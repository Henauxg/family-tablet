//! The file of a signed Android app.
//!
//! The end of the file holds a block of numbered entries, which Android's signature is one of. The
//! signature (version 2 or 3) covers the rest of the file and not the other entries, so the server
//! can add one without the key.
//!
//! See <https://source.android.com/docs/security/features/apksigning/v2>.

/// The last record of a ZIP file without a comment. It says where the list of the files starts.
const END_LENGTH: usize = 22;
const END_MARK: &[u8] = b"PK\x05\x06";
const LIST_OFFSET_AT: usize = 16;

const BLOCK_MARK: &[u8] = b"APK Sig Block 42";
/// Android's tools fill the block with this entry, up to a whole number of pages.
const PADDING: u32 = 0x4272_6577;
const PAGE: usize = 4096;
const LENGTH_BYTES: usize = size_of::<u64>();
const ID_BYTES: usize = size_of::<u32>();
/// The block's length is written at both ends, and it does not count the first one.
const BLOCK_END: usize = LENGTH_BYTES + BLOCK_MARK.len();

/// Returns a copy of the app with one more entry, or `None` when the file has no such block.
pub fn with_entry(apk: &[u8], id: u32, value: &[u8]) -> Option<Vec<u8>> {
    let (rest, end) = apk.split_at_checked(apk.len().checked_sub(END_LENGTH)?)?;
    let (end_start, end_rest) = end
        .strip_prefix(END_MARK)
        .and(end.split_at_checked(LIST_OFFSET_AT))?;
    let (list_offset, end_rest) = end_rest.split_first_chunk()?;
    let list_offset = usize::try_from(u32::from_le_bytes(*list_offset)).ok()?;
    let (before_list, list) = rest.split_at_checked(list_offset)?;

    let (before_mark, length) = before_list.strip_suffix(BLOCK_MARK)?.split_last_chunk()?;
    let entries_length = to_length(*length)?.checked_sub(BLOCK_END)?;
    let entries_at = before_mark.len().checked_sub(entries_length)?;
    let (before_entries, entries) = before_mark.split_at_checked(entries_at)?;
    let contents = before_entries.strip_suffix(length)?;

    let mut entries = without_padding(entries)?;
    push_entry(&mut entries, id, value)?;
    let unpadded = LENGTH_BYTES + entries.len() + LENGTH_BYTES + ID_BYTES + BLOCK_END;
    let padding = vec![0; unpadded.next_multiple_of(PAGE) - unpadded];
    push_entry(&mut entries, PADDING, &padding)?;

    let length = u64::try_from(entries.len() + BLOCK_END).ok()?.to_le_bytes();
    let list_offset = contents.len() + LENGTH_BYTES + entries.len() + BLOCK_END;
    let list_offset = u32::try_from(list_offset).ok()?.to_le_bytes();
    let parts = [
        contents,
        &length,
        &entries,
        &length,
        BLOCK_MARK,
        list,
        end_start,
        &list_offset,
        end_rest,
    ];
    Some(parts.concat())
}

fn without_padding(mut entries: &[u8]) -> Option<Vec<u8>> {
    let mut kept = Vec::with_capacity(entries.len());
    while !entries.is_empty() {
        let (length, rest) = entries.split_first_chunk()?;
        let (entry, rest) = rest.split_at_checked(to_length(*length)?)?;
        if !entry.starts_with(&PADDING.to_le_bytes()) {
            kept.extend_from_slice(length);
            kept.extend_from_slice(entry);
        }
        entries = rest;
    }
    Some(kept)
}

fn push_entry(entries: &mut Vec<u8>, id: u32, value: &[u8]) -> Option<()> {
    let length = u64::try_from(ID_BYTES + value.len()).ok()?;
    entries.extend_from_slice(&length.to_le_bytes());
    entries.extend_from_slice(&id.to_le_bytes());
    entries.extend_from_slice(value);
    Some(())
}

fn to_length(bytes: [u8; LENGTH_BYTES]) -> Option<usize> {
    usize::try_from(u64::from_le_bytes(bytes)).ok()
}

/// A small file with the parts that `with_entry` reads.
#[cfg(test)]
pub fn sample(signature: &[u8]) -> Vec<u8> {
    let mut entries = Vec::new();
    push_entry(&mut entries, 0x7109_871a, signature).unwrap();
    let length = u64::try_from(entries.len() + BLOCK_END)
        .unwrap()
        .to_le_bytes();
    let mut file = b"contents".to_vec();
    for part in [&length, entries.as_slice(), &length, BLOCK_MARK] {
        file.extend_from_slice(part);
    }
    let list_offset = u32::try_from(file.len()).unwrap().to_le_bytes();
    for part in [b"list", END_MARK, &[0; 12], &list_offset, &[0; 2]] {
        file.extend_from_slice(part);
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: u32 = 7;

    /// The place of the list, as the end of the file gives it.
    fn list_offset(file: &[u8]) -> usize {
        let (offset, _) = file[file.len() - 6..].split_first_chunk().unwrap();
        usize::try_from(u32::from_le_bytes(*offset)).unwrap()
    }

    #[test]
    fn an_entry_goes_beside_the_signature_and_moves_nothing_else() {
        // The second signature leaves no place for the entry in the first page.
        for signature in [vec![1; 100], vec![1; 4030]] {
            let file = with_entry(&sample(&signature), ID, b"hello").unwrap();
            let (before_list, list) = file.split_at(list_offset(&file));
            assert!(list.starts_with(b"list"));
            let block = before_list.strip_prefix(b"contents").unwrap();
            assert_eq!(block.len() % PAGE, 0);
            assert!(block.ends_with(BLOCK_MARK));

            let mut expected = Vec::new();
            push_entry(&mut expected, 0x7109_871a, &signature).unwrap();
            push_entry(&mut expected, ID, b"hello").unwrap();
            assert!(block[LENGTH_BYTES..].starts_with(&expected));
        }
    }

    #[test]
    fn the_padding_is_made_again() {
        let once = with_entry(&sample(&[1; 100]), ID, b"hello").unwrap();
        let twice = with_entry(&once, ID, b"hello").unwrap();
        assert_eq!(twice.len(), once.len());
    }

    #[test]
    fn another_file_gets_no_entry() {
        let signed = sample(&[1; 100]);
        let mut wrong_length = signed.clone();
        wrong_length[8] += 1;
        let mut wrong_place = signed.clone();
        let place = wrong_place.len() - 6;
        wrong_place[place] += 1;
        let cut = signed[1..].to_vec();
        for file in [
            Vec::new(),
            b"abc".to_vec(),
            vec![0; 100],
            wrong_length,
            wrong_place,
            cut,
        ] {
            assert_eq!(with_entry(&file, ID, b"hello"), None);
        }
    }
}
