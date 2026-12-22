//! `#[derive(Validate)]`, compiled and run: every rule, the order and the names of the messages, and nesting.

#![deny(warnings, missing_docs, unused_qualifications, clippy::pedantic)]
// Clippy allows `unwrap` in test functions only. The handlers are as short as a test needs.
#![allow(clippy::unwrap_used, clippy::unused_self)]

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    marker::PhantomData,
    sync::Arc,
};

use pravel::prelude::*;
use pravel_testing::{Test, request};
use pravel_validation::Rules;
use pravel_validation_macros::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

/// One field for each rule over a text.
#[derive(Validate)]
struct Texts {
    #[is_not_empty]
    not_empty: String,
    #[min_length(2)]
    min: String,
    #[max_length(2)]
    max: Box<str>,
    #[length(2, 3)]
    length: &'static str,
    #[is_email]
    email: String,
    #[is_url]
    url: String,
    #[is_uuid]
    uuid: String,
    #[matches("^a+$")]
    pattern: String,
    #[is_in(["red", "blue"])]
    colour: String,
}

/// Returns texts that keep every rule, at the bounds.
fn texts() -> Texts {
    Texts {
        not_empty: "a".into(),
        min: "éé".into(),
        max: "éé".into(),
        length: "abc",
        email: "user@bücher.example".into(),
        url: "https://example.com/a".into(),
        uuid: "67e55044-10b1-426f-9247-bb680e5fe0c8".into(),
        pattern: "aa".into(),
        colour: "blue".into(),
    }
}

/// Each attribute over a text calls its rule, with its message; lengths count characters (VA-8).
#[test]
fn rules_over_a_text() {
    assert_eq!(texts().validate(), Vec::<String>::new());
    let broken = Texts {
        not_empty: String::new(),
        min: "é".into(),
        max: "abc".into(),
        length: "a",
        email: "a@b".into(),
        url: "javascript:alert(1)".into(),
        uuid: "67e55044".into(),
        pattern: "ab".into(),
        colour: "green".into(),
    };
    assert_eq!(
        broken.validate(),
        [
            "not_empty should not be empty",
            "min must be longer than or equal to 2 characters",
            "max must be shorter than or equal to 2 characters",
            "length must be longer than or equal to 2 characters",
            "email must be an email",
            "url must be a URL address",
            "uuid must be a UUID",
            "pattern must match /^a+$/ regular expression",
            "colour must be one of the following values: red, blue",
        ]
    );
    let long = Texts {
        length: "abcd",
        ..texts()
    };
    assert_eq!(
        long.validate(),
        ["length must be shorter than or equal to 3 characters"]
    );
}

/// One field for each rule over a number or a list.
#[derive(Validate)]
struct Numbers {
    #[min(1)]
    #[max(10)]
    whole: i64,
    #[min(0.5)]
    #[max(1.5)]
    real: f64,
    #[is_positive]
    positive: u8,
    #[array_not_empty]
    not_empty: Vec<u8>,
    #[array_min_size(2)]
    #[array_max_size(3)]
    sized: [u8; 2],
    #[array_unique]
    unique: Vec<u8>,
    #[array_unique(String::len)]
    lengths: Vec<String>,
}

/// Returns numbers and lists that keep every rule, at the bounds.
fn numbers() -> Numbers {
    Numbers {
        whole: 1,
        real: 1.5,
        positive: 1,
        not_empty: vec![0],
        sized: [1, 2],
        unique: vec![1, 2],
        lengths: vec!["a".into(), "bb".into()],
    }
}

/// Each attribute over a number or a list calls its rule, with its message; `NaN` breaks both bounds (VA-8).
#[test]
fn rules_over_a_number_and_a_list() {
    assert_eq!(numbers().validate(), Vec::<String>::new());
    let broken = Numbers {
        whole: 11,
        real: f64::NAN,
        positive: 0,
        not_empty: vec![],
        sized: [1, 2],
        unique: vec![1, 1],
        lengths: vec!["a".into(), "b".into()],
    };
    assert_eq!(
        broken.validate(),
        [
            "whole must not be greater than 10",
            "real must not be greater than 1.5",
            "real must not be less than 0.5",
            "positive must be a positive number",
            "not_empty should not be empty",
            "All unique's elements must be unique",
            "All lengths's elements must be unique",
        ]
    );
    let low = Numbers {
        whole: 0,
        not_empty: vec![0],
        ..numbers()
    };
    assert_eq!(low.validate(), ["whole must not be less than 1"]);
}

/// The sizes of a list, whose length can change.
#[derive(Validate)]
struct Sized2 {
    #[array_min_size(2)]
    #[array_max_size(3)]
    items: Vec<u8>,
}

/// The bounds of a list are included.
#[test]
fn sizes_of_a_list() {
    let sized = |length| Sized2 {
        items: vec![0; length],
    };
    assert_eq!(sized(2).validate(), Vec::<String>::new());
    assert_eq!(sized(3).validate(), Vec::<String>::new());
    assert_eq!(
        sized(1).validate(),
        ["items must contain at least 2 elements"]
    );
    assert_eq!(
        sized(4).validate(),
        ["items must contain no more than 3 elements"]
    );
}

/// Options, rules for items, own messages and own rules.
#[derive(Validate)]
#[validate_by(|form| form.low <= form.high, "low must not be above high")]
#[validate_by(Form::is_not_reserved, "these bounds are reserved")]
struct Form {
    #[is_email]
    contact: Option<String>,
    #[min(1)]
    count: Option<u32>,
    #[array_not_empty]
    list: Option<Vec<u8>>,
    #[max_length(2, each)]
    tags: Vec<String>,
    #[min(1, message = "no zero", each)]
    ids: Option<Vec<u32>>,
    #[validate_by(|number| number % 2 == 0, "even must be even")]
    #[is_positive(message = concat!("even ", "must be above zero"))]
    even: i32,
    #[matches("^x", each, message = "codes start with x")]
    codes: Vec<String>,
    low: u8,
    high: u8,
}

impl Form {
    /// Refuses the bounds 7 and 7.
    fn is_not_reserved(&self) -> bool {
        (self.low, self.high) != (7, 7)
    }
}

/// Returns a form that keeps every rule, with nothing in its options.
fn form() -> Form {
    Form {
        contact: None,
        count: None,
        list: None,
        tags: vec!["ab".into()],
        ids: None,
        even: 2,
        codes: vec![],
        low: 1,
        high: 2,
    }
}

/// VA-3 and VA-4: `None` breaks no rule; `each` gives one message for a rule, however many items break it.
#[test]
fn options_items_messages_and_own_rules() {
    assert_eq!(form().validate(), Vec::<String>::new());
    let broken = Form {
        contact: Some("x".into()),
        count: Some(0),
        list: Some(vec![]),
        tags: vec!["abc".into(), "abcd".into()],
        ids: Some(vec![0, 0]),
        even: -1,
        codes: vec!["y".into()],
        low: 3,
        high: 2,
    };
    assert_eq!(
        broken.validate(),
        [
            "contact must be an email",
            "count must not be less than 1",
            "list should not be empty",
            "each value in tags must be shorter than or equal to 2 characters",
            "no zero",
            "even must be above zero",
            "even must be even",
            "codes start with x",
            "low must not be above high",
        ]
    );
    let reserved = Form {
        low: 7,
        high: 7,
        ..form()
    };
    assert_eq!(reserved.validate(), ["these bounds are reserved"]);
}

/// Another name of an optional number.
type Maybe = Option<u8>;

/// Rules of the application on fields that may be missing.
#[derive(Validate)]
struct Missing<T: Copy> {
    #[validate_by(Option::is_none, "text must be missing")]
    #[is_not_empty]
    text: Option<String>,
    #[validate_by(Option::is_none, "alias must be missing")]
    alias: Maybe,
    #[validate_by(Option::is_none, "items must be missing", each)]
    items: Option<Vec<Option<u8>>>,
    #[validate_nested(skip)]
    #[validate_by(Option::is_none, "generic must be missing")]
    generic: Option<T>,
    #[validate_by(|number| *number > 0, "number must be given")]
    number: u8,
}

/// VA-3: a function is asked about a value and never about `None`, whatever the type is called; also for `each`.
#[test]
fn a_function_is_not_asked_about_a_missing_value() {
    #[derive(Validate)]
    struct Refused {
        #[validate_by(|_| false, "refused")]
        value: Option<u8>,
        #[validate_by(|_| false, "an item is refused", each)]
        items: Vec<Option<u8>>,
    }
    let refused = |value| Refused {
        value,
        items: vec![value],
    };
    assert_eq!(refused(None).validate(), Vec::<String>::new());
    assert_eq!(
        refused(Some(1)).validate(),
        ["refused", "an item is refused"]
    );
    let given = Missing {
        text: Some(String::new()),
        alias: Some(1),
        items: Some(vec![None, Some(1)]),
        generic: Some(1),
        number: 0,
    };
    assert_eq!(
        given.validate(),
        [
            "text should not be empty",
            "text must be missing",
            "alias must be missing",
            "items must be missing",
            "generic must be missing",
            "number must be given",
        ]
    );
}

/// The names that serde gives.
#[derive(Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
struct Named {
    #[min(1)]
    product_id: i64,
    #[serde(rename = "qty")]
    #[min(1)]
    quantity: i64,
    #[serde(flatten)]
    #[validate_nested]
    rest: Item,
}

/// One item of an order.
#[derive(Deserialize, Validate)]
struct Item {
    #[min(1)]
    number: i64,
}

/// VA-1, VA-2 and VA-6: the order of the fields, the names of the JSON, no path for a flattened field.
#[test]
fn names_of_the_json() {
    let named: Named =
        serde_json::from_value(json!({ "productId": 0, "qty": 0, "number": 0 })).unwrap();
    assert_eq!(
        named.validate(),
        [
            "productId must not be less than 1",
            "qty must not be less than 1",
            "number must not be less than 1",
        ]
    );
}

/// Every way to contain a DTO, without one attribute.
#[derive(Validate)]
struct Containers {
    one: Item,
    optional: Option<Item>,
    #[array_max_size(1)]
    list: Vec<Item>,
    maybe: Option<Vec<Item>>,
    matrix: Vec<Vec<Item>>,
    boxed: Box<Item>,
    hashed: HashMap<String, Item>,
    sorted: BTreeMap<u8, Item>,
    deep: Vec<Middle>,
    #[validate_nested(skip)]
    skipped: Item,
}

/// A level between.
#[derive(Validate)]
struct Middle {
    item: Item,
}

/// VA-1, VA-5 and VA-6: nested types are validated, after the rules of their field, with their path.
#[test]
fn nested_types_are_validated() {
    let bad = || Item { number: 0 };
    let good = || Item { number: 1 };
    let containers = Containers {
        one: bad(),
        optional: Some(bad()),
        list: vec![good(), bad()],
        maybe: Some(vec![bad()]),
        matrix: vec![vec![good(), bad()]],
        boxed: Box::new(bad()),
        hashed: HashMap::from([("key".to_owned(), bad())]),
        sorted: BTreeMap::from([(7, bad())]),
        deep: vec![Middle { item: bad() }],
        skipped: bad(),
    };
    let paths = [
        "one",
        "optional",
        "list.1",
        "maybe.0",
        "matrix.0.1",
        "boxed",
        "hashed.key",
        "sorted.7",
        "deep.0.item",
    ];
    let mut expected: Vec<_> = paths
        .iter()
        .map(|path| format!("{path}.number must not be less than 1"))
        .collect();
    expected.insert(2, "list must contain no more than 1 elements".to_owned());
    assert_eq!(containers.validate(), expected);
    assert_eq!(containers.skipped.number, 0);
}

/// An item that a set can hold.
#[derive(PartialEq, Eq, Hash, PartialOrd, Ord, Validate)]
struct Entry {
    #[min(1)]
    number: i64,
}

/// The other containers of the core, without one attribute.
#[derive(Validate)]
struct Others {
    array: [Entry; 2],
    shared: Arc<Entry>,
    queue: VecDeque<Entry>,
    ordered: BTreeSet<Entry>,
    hashed: HashSet<Entry>,
}

/// VA-5: a broken rule inside an array, an `Arc` or a set is reported too; a set adds no index.
#[test]
fn arrays_shared_values_and_sets_are_validated() {
    let entry = |number| Entry { number };
    let others = Others {
        array: [entry(1), entry(0)],
        shared: Arc::new(entry(0)),
        queue: VecDeque::from([entry(0)]),
        ordered: BTreeSet::from([entry(0)]),
        hashed: HashSet::from([entry(0)]),
    };
    let paths = ["array.1", "shared", "queue.0", "ordered.0", "hashed"];
    let expected: Vec<_> = paths
        .iter()
        .map(|path| format!("{path}.number must not be less than 1"))
        .collect();
    assert_eq!(others.validate(), expected);
}

/// A key of a map without a text: it has no `Display`.
#[derive(PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Currency {
    Dong,
    Euro,
    Yen,
}

/// Maps whose key has no text, without one attribute.
#[derive(Validate)]
// The box is what the test is about.
#[allow(clippy::box_collection)]
struct Prices {
    ordered: BTreeMap<Currency, Entry>,
    hashed: HashMap<Currency, Entry>,
    optional: Option<HashMap<Currency, Entry>>,
    boxed: Box<BTreeMap<Currency, Entry>>,
    shared: Arc<BTreeMap<Currency, Entry>>,
    lists: BTreeMap<Currency, Vec<Entry>>,
    list: Vec<HashMap<Currency, Entry>>,
    maybe: Option<Vec<BTreeMap<Currency, Entry>>>,
    array: [BTreeMap<Currency, Entry>; 1],
    slice: Box<[BTreeMap<Currency, Entry>]>,
    queue: VecDeque<BTreeMap<Currency, Entry>>,
    plain: HashMap<Currency, u8>,
    #[validate_nested(skip)]
    skipped: BTreeMap<Currency, Entry>,
}

/// VA-5: a map whose key has no `Display` is validated too, with the position of the entry in the path. The messages
/// of a `HashMap` are sorted.
#[test]
fn maps_with_a_key_without_text_are_validated() {
    let bad = || Entry { number: 0 };
    let one = || BTreeMap::from([(Currency::Dong, bad())]);
    let prices = Prices {
        ordered: BTreeMap::from([
            (Currency::Yen, bad()),
            (Currency::Euro, Entry { number: 1 }),
            (Currency::Dong, bad()),
        ]),
        hashed: HashMap::from([(Currency::Yen, bad()), (Currency::Euro, bad())]),
        optional: Some(HashMap::from([(Currency::Euro, bad())])),
        boxed: Box::new(one()),
        shared: Arc::new(one()),
        lists: BTreeMap::from([(Currency::Euro, vec![Entry { number: 1 }, bad()])]),
        list: vec![HashMap::new(), HashMap::from([(Currency::Euro, bad())])],
        maybe: Some(vec![one()]),
        array: [one()],
        slice: Box::new([one()]),
        queue: VecDeque::from([one()]),
        plain: HashMap::from([(Currency::Euro, 0)]),
        skipped: one(),
    };
    let paths = [
        "ordered.0",
        "ordered.2",
        "hashed.0",
        "hashed.1",
        "optional.0",
        "boxed.0",
        "shared.0",
        "lists.0.1",
        "list.1.0",
        "maybe.0.0",
        "array.0.0",
        "slice.0.0",
        "queue.0.0",
    ];
    let expected: Vec<_> = paths
        .iter()
        .map(|path| format!("{path}.number must not be less than 1"))
        .collect();
    assert_eq!(prices.validate(), expected);
    assert_eq!(prices.plain.len() + prices.skipped.len(), 2);
}

/// Slices behind a pointer, without one attribute and with one.
#[derive(Validate)]
struct Slices {
    boxed: Box<[Item]>,
    shared: Arc<[Item]>,
    #[validate_nested]
    marked: Box<[Item]>,
}

/// VA-5: the items of a `Box<[T]>` and of an `Arc<[T]>` are validated, with their index.
#[test]
fn slices_behind_a_pointer_are_validated() {
    let items = || [Item { number: 1 }, Item { number: 0 }];
    let slices = Slices {
        boxed: Box::new(items()),
        shared: Arc::new(items()),
        marked: Box::new(items()),
    };
    let expected = ["boxed.1", "shared.1", "marked.1"]
        .map(|path| format!("{path}.number must not be less than 1"));
    assert_eq!(slices.validate(), expected);
}

/// A generic DTO, with every field that names the parameter decided.
#[derive(Validate)]
struct Page<'a, T: Validate, U> {
    #[validate_nested]
    #[array_not_empty]
    items: Vec<T>,
    label: &'a str,
    #[validate_nested(skip)]
    raw: Vec<U>,
    marker: PhantomData<U>,
    title: Item,
}

/// VA-7: a generic struct validates what `validate_nested` marks.
#[test]
fn a_generic_struct_validates_what_is_marked() {
    #[derive(Validate)]
    struct Wrapper<T: Validate> {
        #[validate_nested]
        value: T,
    }
    let wrapper = Wrapper {
        value: Item { number: 0 },
    };
    assert_eq!(wrapper.validate(), ["value.number must not be less than 1"]);
    let page = Page::<Item, u8> {
        items: vec![Item { number: 1 }],
        label: "first",
        raw: vec![1],
        marker: PhantomData,
        title: Item { number: 0 },
    };
    assert_eq!(page.validate(), ["title.number must not be less than 1"]);
    assert_eq!(page.raw.len() + page.items.len() + page.label.len(), 7);
    assert_eq!(page.marker, PhantomData);
}

/// Declares a DTO whose pattern is an argument of `macro_rules!`.
macro_rules! coded {
    ($name:ident, $pattern:literal) => {
        /// A code.
        #[derive(Validate)]
        struct $name {
            #[matches($pattern)]
            code: String,
        }
    };
}

coded!(Coded, "^[0-9]+$");

/// `#[matches]` works next to `matches!` of std, with two patterns in one struct and inside `macro_rules!`.
#[test]
fn matches_next_to_the_macro_of_std() {
    #[derive(Validate)]
    struct Codes {
        #[matches("^a")]
        first: String,
        #[matches("z$")]
        #[validate_by(|text| matches!(text.as_str(), "z" | "yz"), "second is unknown")]
        second: String,
    }
    let codes = Codes {
        first: "b".into(),
        second: "a".into(),
    };
    assert_eq!(
        codes.validate(),
        [
            "first must match /^a/ regular expression",
            "second is unknown",
            "second must match /z$/ regular expression",
        ]
    );
    let numeric = Coded { code: "a".into() };
    assert_eq!(
        numeric.validate(),
        ["code must match /^[0-9]+$/ regular expression"]
    );
}

/// The DTO of the end to end test.
#[derive(Deserialize, Validate)]
struct CreateOrderDto {
    #[matches("^[A-Z]{2}$", message = "country must be two capital letters")]
    country: String,
    #[array_min_size(1)]
    items: Vec<Item>,
    #[is_email]
    contact: Option<String>,
}

/// The same DTO with its rules written by hand.
#[derive(Deserialize)]
struct ByHand(CreateOrderDtoFields);

/// The fields of [`ByHand`].
#[derive(Deserialize)]
struct CreateOrderDtoFields {
    country: String,
    items: Vec<Item>,
    contact: Option<String>,
}

impl Validate for ByHand {
    /// Checks the country, the items and the contact, as the derive does.
    fn validate(&self) -> Vec<String> {
        static COUNTRY: pravel_validation::Pattern = pravel_validation::Pattern::new("^[A-Z]{2}$");
        let fields = &self.0;
        let mut rules = Rules::new();
        rules
            .property("country", &fields.country)
            .matches(&COUNTRY)
            .message("country must be two capital letters");
        rules.property("items", &fields.items).array_min_size(1);
        rules.nested("items", &fields.items);
        rules.property("contact", &fields.contact).is_email();
        rules.finish()
    }
}

/// Takes orders.
struct OrdersController;

/// The routes of the orders.
#[controller("orders")]
impl OrdersController {
    /// Creates the controller.
    fn new() -> Self {
        Self
    }

    /// Takes an order, without an attribute on the parameter.
    #[post("")]
    fn create(&self, dto: CreateOrderDto) -> String {
        dto.country
    }

    /// Takes an order whose rules are written by hand.
    #[post("by-hand")]
    fn create_by_hand(&self, dto: ByHand) -> String {
        dto.0.country
    }
}

/// Lists the controller.
#[module(controllers = [OrdersController])]
struct AppModule;

/// PV-R7 and VA-11: a `POST` with broken rules answers 400 with the list, the same as by hand; a value of the wrong
/// type fails before the rules; a valid one passes.
#[tokio::test]
async fn a_post_is_validated() {
    let module = Test::create_testing_module::<AppModule>()
        .compile()
        .await
        .unwrap();
    let mut app = module.create_application();
    app.init().await.unwrap();
    let broken = json!({ "country": "vn", "items": [{ "number": 0 }], "contact": "x" });
    let expected = json!({
        "statusCode": 400,
        "message": [
            "country must be two capital letters",
            "items.0.number must not be less than 1",
            "contact must be an email",
        ],
        "error": "Bad Request",
    });
    for path in ["/orders", "/orders/by-hand"] {
        let answer = request(&app).post(path).json(&broken).send().await.unwrap();
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
        assert_eq!(answer.json::<Value>().unwrap(), expected);
        let valid = json!({ "country": "VN", "items": [{ "number": 1 }] });
        let answer = request(&app).post(path).json(&valid).send().await.unwrap();
        assert_eq!(answer.text(), "VN");
    }
    let wrong = json!({ "country": "vn", "items": 1 });
    let answer = request(&app)
        .post("/orders")
        .json(&wrong)
        .send()
        .await
        .unwrap();
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert!(!answer.text().contains("two capital letters"));
}
