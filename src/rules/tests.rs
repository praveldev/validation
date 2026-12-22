//! Tests of the rules: each one at, inside and outside its bound, with its exact message.

use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
};

use pravel::Validate;

use crate::{__private::NestedProbe, Pattern, Property, Rules};

/// Runs `rules` on a property called `p` with this value and returns the messages.
fn check<T: ?Sized>(
    value: &T,
    rules: impl for<'r> FnOnce(Property<'r, T>) -> Property<'r, T>,
) -> Vec<String> {
    let mut collected = Rules::new();
    rules(collected.property("p", value));
    collected.finish()
}

/// Asserts that `rules` accept every value of `good` and answer `message` for every value of `bad`.
fn table<'a>(
    good: &[&'a str],
    bad: &[&'a str],
    message: &str,
    rules: impl for<'r> Fn(Property<'r, str>) -> Property<'r, str>,
) {
    for text in good {
        let messages = check::<str>(text, &rules);
        assert!(messages.is_empty(), "{text:?}: {messages:?}");
    }
    for text in bad {
        assert_eq!(check::<str>(text, &rules), [message], "{text:?}");
    }
}

/// `is_not_empty` refuses the empty text only.
#[test]
fn text_that_is_not_empty() {
    table(&["a", " "], &[""], "p should not be empty", |p| {
        p.is_not_empty()
    });
}

/// The lengths count characters, not bytes (VA-8), and accept the bound itself.
#[test]
fn lengths_count_characters() {
    table(
        &["abc", "äöü", "abcd"],
        &["ab", "ää", ""],
        "p must be longer than or equal to 3 characters",
        |p| p.min_length(3),
    );
    table(
        &["", "ab", "äöü"],
        &["abcd", "ääää"],
        "p must be shorter than or equal to 3 characters",
        |p| p.max_length(3),
    );
}

/// `length` names the bound that is broken.
#[test]
fn length_names_the_broken_bound() {
    table(
        &["ab", "abcd"],
        &["a"],
        "p must be longer than or equal to 2 characters",
        |p| p.length(2, 4),
    );
    table(
        &["abc"],
        &["abcde"],
        "p must be shorter than or equal to 4 characters",
        |p| p.length(2, 4),
    );
}

/// An email has a dot in its domain, and the domain may be international, but not an IP address (VA-9).
#[test]
fn emails() {
    table(
        &["a@b.co", "first.last+tag@sub.example.org", "a@bücher.de"],
        &[
            "a@b",
            "a.b.co",
            "@b.co",
            "a@",
            "a b@c.de",
            "a@[192.168.0.1]",
            "a@b.co[192.168.0.1]",
            "a@[::ffff:192.168.0.1]",
            "a@192.168.0.1",
            "",
        ],
        "p must be an email",
        |p| p.is_email(),
    );
}

/// A URL has one of three schemes and a dot in its host (VA-9). Text that a parser would repair is refused.
#[test]
fn urls() {
    table(
        &[
            "http://example.com",
            "HTTPS://user:secret@example.com:8080/a?b=c#d",
            "ftp://files.example.org/a.txt",
            "https://bücher.de",
        ],
        &[
            "javascript:alert(1)",
            "example.com",
            "mailto:a@b.co",
            "file://a.b/c",
            "http://localhost",
            "http://localhost/a.b",
            "http://localhost?a.b",
            "http://a.b@localhost",
            "http://localhost\\.example.com",
            "http:///example.com",
            "http:example.com",
            " http://example.com",
            "http://example.com ",
            "http://exam\nple.com",
            "http://example.com/<a>",
            "",
        ],
        "p must be a URL address",
        |p| p.is_url(),
    );
}

/// A UUID is 32 hexadecimal digits in five groups, of any version.
#[test]
fn uuids() {
    table(
        &[
            "00000000-0000-0000-0000-000000000000",
            "123E4567-e89b-12d3-a456-426614174000",
        ],
        &[
            "123e4567e89b12d3a456426614174000",
            "123e4567-e89b-12d3-a456-42661417400",
            "123e4567-e89b-12d3-a456-4266141740000",
            "123e4567-e89b-12d3-a456-42661417400g",
            "123e4567-e89b-12d3-a4560426614174000",
            "{123e4567-e89b-12d3-a456-426614174000}",
        ],
        "p must be a UUID",
        |p| p.is_uuid(),
    );
}

/// A pattern is searched anywhere in the text unless it has anchors, and the message shows it.
#[test]
fn patterns() {
    static ANCHORED: Pattern = Pattern::new("^[A-Z]{2}$");
    static ANYWHERE: Pattern = Pattern::new("[0-9]");
    table(
        &["VN"],
        &["vn", "VNM", ""],
        "p must match /^[A-Z]{2}$/ regular expression",
        |p| p.matches(&ANCHORED),
    );
    table(
        &["a1b"],
        &["ab"],
        "p must match /[0-9]/ regular expression",
        |p| p.matches(&ANYWHERE),
    );
}

/// The message writes a slash as JavaScript does: escaped, unless it is so already or is in a character class.
#[test]
fn slashes_in_patterns() {
    static SLASHES: Pattern = Pattern::new(r"^a/b\/c[/\]/]\[/$");
    table(
        &["a/b/c/[/", "a/b/c][/"],
        &["a"],
        r"p must match /^a\/b\/c[/\]/]\[\/$/ regular expression",
        |p| p.matches(&SLASHES),
    );
}

/// A pattern that does not compile breaks its rule for every text (VA-10).
#[test]
fn a_wrong_pattern_never_passes() {
    static WRONG: Pattern = Pattern::new("(");
    table(
        &[],
        &["", "(", "a"],
        "p must match /(/ regular expression",
        |p| p.matches(&WRONG),
    );
}

/// `is_in` compares whole texts, and lists the allowed ones.
#[test]
fn one_of_a_list() {
    table(
        &["a", "b"],
        &["A", "ab", ""],
        "p must be one of the following values: a, b",
        |p| p.is_in(&["a", "b"]),
    );
}

/// The kinds of text are checked, and `None` breaks no rule (VA-3).
#[test]
fn kinds_of_text_and_none() {
    /// Returns what `min_length(2)` says about a value of some kind of text.
    fn short<T: crate::AsText>(value: T) -> usize {
        check(&value, |p| p.min_length(2)).len()
    }
    assert_eq!(short(String::from("a")), 1);
    assert_eq!(short(Box::<str>::from("a")), 1);
    assert_eq!(short(Cow::Borrowed("a")), 1);
    assert_eq!(short("a"), 1);
    assert_eq!(short(Some("a")), 1);
    assert_eq!(short(Some(Some(String::from("a")))), 1);
    assert_eq!(short(None::<String>), 0);
}

/// `min` and `max` accept the bound itself; `is_positive` refuses zero.
#[test]
fn numbers() {
    let low = ["p must not be less than 1"];
    assert_eq!(check(&0_i64, |p| p.min(1)), low);
    assert!(check(&1_i64, |p| p.min(1)).is_empty());
    let high = ["p must not be greater than 1000"];
    assert_eq!(check(&1001_u32, |p| p.max(1000)), high);
    assert!(check(&1000_u32, |p| p.max(1000)).is_empty());
    let positive = ["p must be a positive number"];
    assert_eq!(check(&0_i8, |p| p.is_positive()), positive);
    assert_eq!(check(&-0.0_f64, |p| p.is_positive()), positive);
    assert!(check(&0.1_f32, |p| p.is_positive()).is_empty());
    assert_eq!(
        check(&1.0_f64, |p| p.min(1.5)),
        ["p must not be less than 1.5"]
    );
    assert!(check(&u128::MAX, |p| p.min(u128::MAX)).is_empty());
}

/// `NaN` breaks every rule over a number (VA-8), and `None` breaks none (VA-3).
#[test]
fn nan_and_none() {
    let messages = check(&f64::NAN, |p| p.min(0.0).max(1.0).is_positive());
    assert_eq!(messages.len(), 3);
    assert_eq!(check(&Some(f32::NAN), |p| p.max(1.0)).len(), 1);
    assert!(check(&None::<f64>, |p| p.min(0.0).max(1.0).is_positive()).is_empty());
    assert_eq!(check(&Some(0_usize), |p| p.min(1)).len(), 1);
}

/// The sizes of a list accept the bound itself, for every kind of list.
#[test]
fn sizes_of_lists() {
    let empty = ["p should not be empty"];
    assert_eq!(check(&Vec::<u8>::new(), |p| p.array_not_empty()), empty);
    assert!(check(&[1], |p| p.array_not_empty()).is_empty());
    let few = ["p must contain at least 2 elements"];
    assert_eq!(check(&vec![1], |p| p.array_min_size(2)), few);
    assert!(check(&[1, 2], |p| p.array_min_size(2)).is_empty());
    let many = ["p must contain no more than 2 elements"];
    assert_eq!(check::<[u8]>(&[1, 2, 3], |p| p.array_max_size(2)), many);
    assert!(check(&Some(vec![1, 2]), |p| p.array_max_size(2)).is_empty());
    assert_eq!(
        check(&Some(Vec::<u8>::new()), |p| p.array_not_empty()),
        empty
    );
    assert!(check(&None::<Vec<u8>>, |p| p.array_not_empty().array_min_size(1)).is_empty());
}

/// Uniqueness is of the items, or of their keys.
#[test]
fn unique_items() {
    let message = ["All p's elements must be unique"];
    assert_eq!(check(&vec!["a", "b", "a"], |p| p.array_unique()), message);
    assert!(check(&vec!["a", "b"], |p| p.array_unique()).is_empty());
    assert!(check(&Vec::<u8>::new(), |p| p.array_unique()).is_empty());
    let items = vec![(1, "a"), (2, "a")];
    assert!(check(&items, |p| p.array_unique_by(|item| item.0)).is_empty());
    assert_eq!(check(&items, |p| p.array_unique_by(|item| item.1)), message);
}

/// A rule of the application gets the value itself and gives its message as it is.
#[test]
fn a_rule_of_the_application() {
    let even = |number: &i32| number % 2 == 0;
    assert_eq!(
        check(&3, |p| p.validate_by(even, "must be even")),
        ["must be even"]
    );
    assert!(check(&2, |p| p.validate_by(even, "must be even")).is_empty());
}

/// After `is_optional`, a function is not asked about `None`, also among the items of a list (VA-3).
#[test]
fn a_rule_of_the_application_skips_none() {
    let refuse = |_: &Option<u8>| false;
    let optional = |value: Option<u8>| {
        check(&value, |p| {
            p.is_optional().validate_by(refuse, "no").message("never")
        })
    };
    assert!(optional(None).is_empty());
    assert_eq!(optional(Some(1)), ["never"]);
    let mut rules = Rules::new();
    rules
        .each("gaps", &[None, Some(1)])
        .is_optional()
        .validate_by(Option::is_none, "one is given");
    rules
        .each("none", &[None])
        .is_optional()
        .validate_by(refuse, "no");
    assert_eq!(rules.finish(), ["one is given"]);
}

/// `message` replaces the message of the rule right before it, and only when that one is broken.
#[test]
fn a_message_of_the_application() {
    assert_eq!(
        check("", |p| p.is_not_empty().message("name it").is_email()),
        ["name it", "p must be an email"]
    );
    assert_eq!(
        check("a", |p| p.min_length(2).is_not_empty().message("unused")),
        ["p must be longer than or equal to 2 characters"]
    );
    assert_eq!(
        check(&1, |p| p.validate_by(|_| false, "a").message("b")),
        ["b"]
    );
    assert_eq!(
        check(&1, |p| p
            .min(2)
            .validate_by(|_| true, "a")
            .message("unused")),
        ["p must not be less than 2"]
    );
}

/// A rule over items gives one message, with `each value in ` in front of the default one (VA-4).
#[test]
fn each_item() {
    let list = vec!["a".to_owned(), "bb".to_owned(), String::new()];
    let mut rules = Rules::new();
    rules.each("tags", &list).min_length(2).max_length(9);
    rules
        .each("tags", &list)
        .is_not_empty()
        .message("no blanks");
    assert_eq!(
        rules.finish(),
        [
            "each value in tags must be longer than or equal to 2 characters",
            "no blanks"
        ]
    );
}

/// `each` works for numbers and lists too, and a missing list or item breaks nothing.
#[test]
fn each_item_of_other_types() {
    let mut rules = Rules::new();
    rules.each("n", &Some(vec![1, 0])).min(1);
    rules.each("l", &[vec![1, 1]]).array_unique();
    rules.each("none", &None::<Vec<u8>>).min(1);
    rules.each("gaps", &[None::<String>]).is_not_empty();
    rules
        .each("v", &[1, 2])
        .validate_by(|n| *n < 2, "too large");
    assert_eq!(
        rules.finish(),
        [
            "each value in n must not be less than 1",
            "each value in All l's elements must be unique",
            "too large"
        ]
    );
}

/// `check` adds its message unless the condition holds, and messages keep the order of the calls (VA-1).
#[test]
fn checks_over_several_properties() {
    let mut rules = Rules::new();
    rules.property("a", "").is_not_empty();
    rules.check(true, "unused").check(false, "a or b is needed");
    rules.property("b", &0).is_positive();
    assert_eq!(
        rules.finish(),
        [
            "a should not be empty",
            "a or b is needed",
            "b must be a positive number"
        ]
    );
}

/// A value with one rule, for the nested ones.
struct Item(u8);

impl Validate for Item {
    /// Breaks its rule for zero.
    fn validate(&self) -> Vec<String> {
        let mut rules = Rules::new();
        rules.property("quantity", &self.0).min(1);
        rules.finish()
    }
}

/// Returns the messages of `value` when it is nested under `name`.
fn nested<T: Validate + ?Sized>(name: &str, value: &T) -> Vec<String> {
    let mut rules = Rules::new();
    rules.nested(name, value);
    rules.finish()
}

/// The prefixes of the containers become a path, and an empty name adds none (VA-6).
#[test]
fn paths_of_nested_values() {
    let tail = "quantity must not be less than 1";
    assert_eq!(nested("item", &Item(0)), [format!("item.{tail}")]);
    assert_eq!(nested("item", &Some(Item(0))), [format!("item.{tail}")]);
    assert_eq!(nested("item", &Box::new(Item(0))), [format!("item.{tail}")]);
    assert_eq!(
        nested("items", &vec![Item(1), Item(0)]),
        [format!("items.1.{tail}")]
    );
    assert_eq!(
        nested("items", &Some(vec![Item(0)])),
        [format!("items.0.{tail}")]
    );
    assert_eq!(
        nested("rows", &vec![vec![Item(0)]]),
        [format!("rows.0.0.{tail}")]
    );
    let map = HashMap::from([("vn".to_owned(), Item(0))]);
    assert_eq!(nested("by", &map), [format!("by.vn.{tail}")]);
    let tree = BTreeMap::from([(7, vec![Item(0)])]);
    assert_eq!(nested("by", &tree), [format!("by.7.0.{tail}")]);
    assert_eq!(nested("", &Item(0)), [tail]);
    assert!(nested("item", &None::<Item>).is_empty());
}

/// Holds an `Item`, for a path of two levels.
struct Order(Vec<Item>);

impl Validate for Order {
    /// Validates the items.
    fn validate(&self) -> Vec<String> {
        nested("items", &self.0)
    }
}

/// Paths grow at each level.
#[test]
fn paths_of_two_levels() {
    assert_eq!(
        nested("order", &Order(vec![Item(0)])),
        ["order.items.0.quantity must not be less than 1"]
    );
}

/// The probe of the derive validates a type with rules and leaves any other alone (VA-5).
#[test]
// The borrow is how the derive picks one of the traits.
#[allow(clippy::needless_borrow)]
fn the_probe_finds_rules() {
    #[allow(unused_imports)]
    use crate::__private::{DetectNested as _, DetectNumbered as _, SkipNested as _};
    let mut rules = Rules::new();
    (&&&NestedProbe(&vec![Item(0)])).__pravel_nested(&mut rules, "items");
    (&&&NestedProbe(&String::new())).__pravel_nested(&mut rules, "name");
    (&&&NestedProbe(&vec![0_u8])).__pravel_nested(&mut rules, "bytes");
    assert_eq!(rules.finish(), ["items.0.quantity must not be less than 1"]);
}
