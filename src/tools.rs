use std::{
    collections::{BTreeSet, HashMap, HashSet},
    io::{self, BufRead},
};

use fs_err as fs;

/// Read tagset + tag dictionary from corpus
pub fn read_dict(
    filename: &str,
    token_field: usize,
    tag_field: usize,
) -> io::Result<(BTreeSet<String>, HashMap<String, HashSet<String>>)> {
    let mut tags = BTreeSet::new();
    let mut norm_tags: HashMap<String, HashSet<String>> = HashMap::new();
    // norm_tags = defaultdict(set)
    let max_field = token_field.max(tag_field);

    let f = fs::File::open(filename)?;
    let mut reader = io::BufReader::new(f);

    for line in reader.lines() {
        let line = line?;
        let fields: Vec<&str> = line.trim_end().split('\t').collect();
        if fields.len() > max_field {
            tags.insert(fields[tag_field].into());
            let token_lower = fields[token_field].to_lowercase();
            norm_tags
                .entry(token_lower)
                .or_default()
                .insert(fields[tag_field].into());
        }
    }
    Ok((tags, norm_tags))
}
