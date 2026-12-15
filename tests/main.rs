use std::collections::HashSet;
use ab_radix_trie::Trie;

#[test]
fn basic_tests() {
    let mut trie: Trie<i32> = Trie::new();
    trie.insert("romanus", None);
    trie.insert("romulus", Some(10));
    trie.insert("rubens", None);
    trie.insert("ruber", None);
    trie.insert("rubicon", None);
    trie.insert("rubicundus", None);

    let results = trie.get_suffixes_values("rom").unwrap();
    let entries = results.into_iter().map(|x| x.key).collect::<HashSet<_>>();
    println!("entries => {:?}", entries);
    assert_eq!(entries.len(), 2);
    assert!(entries.contains("anus"));
    assert!(entries.contains("ulus"));


    // should do nothing
    trie.remove("rom");

    let results = trie.get_suffixes_values("rom").unwrap();
    let entries = results.into_iter().map(|x| x.key).collect::<HashSet<_>>();
    assert_eq!(entries.len(), 2);
    assert!(entries.contains("anus"));
    assert!(entries.contains("ulus"));

    trie.remove("romanus");


    let results = trie.get_suffixes_values("rom").unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results.first().unwrap().key.as_str(), "ulus");
    assert_eq!(results.first().unwrap().val.unwrap(), 10);
}

#[test]
fn test_cloning() {
    let mut trie1: Trie<i32> = Trie::new();
    trie1.insert("romanus", None);
    trie1.insert("romulus", Some(10));
    trie1.insert("rubens", None);
    trie1.insert("ruber", None);
    trie1.insert("rubicon", None);
    trie1.insert("rubicundus", None);

    let mut trie = trie1.clone();
    let results = trie.get_suffixes_values("rom").unwrap();
    let entries = results.into_iter().map(|x| x.key).collect::<HashSet<_>>();
    println!("entries => {:?}", entries);
    assert_eq!(entries.len(), 2);
    assert!(entries.contains("anus"));
    assert!(entries.contains("ulus"));


    // should do nothing
    trie.remove("rom");

    let results = trie.get_suffixes_values("rom").unwrap();
    let entries = results.into_iter().map(|x| x.key).collect::<HashSet<_>>();
    assert_eq!(entries.len(), 2);
    assert!(entries.contains("anus"));
    assert!(entries.contains("ulus"));

    trie.remove("romanus");


    let results = trie.get_suffixes_values("rom").unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results.first().unwrap().key.as_str(), "ulus");
    assert_eq!(results.first().unwrap().val.unwrap(), 10);

}

#[test]
fn test_fuzzy() {
    use ab_radix_trie::MatchingOptions;
    let mut trie: Trie<String> = Trie::new();
    trie.insert("romanus", None);
    trie.insert("rom anus", None);

    let results = trie.get_suffixes_with_matching_options("roma", &MatchingOptions::ignoring_white_space());
    // should return "romanus" and "rom anus"
    println!("{:?}", results);
}
#[test]
fn test_multibyte_prefix() {
    let mut trie: Trie<i32> = Trie::new();
    trie.insert("例子", Some(1));
    trie.insert("例句", Some(2));
    trie.insert("中国", Some(3));

    let results = trie.get_suffixes_values("例").unwrap();
    let entries = results.into_iter().map(|x| x.key).collect::<HashSet<_>>();
    assert_eq!(entries.len(), 2);
    assert!(entries.contains("子"));
    assert!(entries.contains("句"));
}

#[test]
fn test_multibyte_prefix_inside_node() {
    let mut trie: Trie<i32> = Trie::new();
    trie.insert("grønnsak", Some(1));
    trie.insert("gråvær", Some(2));

    let results = trie.get_suffixes_values("grøn").unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results.first().unwrap().key.as_str(), "nsak");
    assert_eq!(results.first().unwrap().val.unwrap(), 1);
}
