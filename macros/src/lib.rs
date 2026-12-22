//! `#[derive(Validate)]`: the rules of a DTO as attributes, as a syntax shell over `Rules` of `pravel-validation`.
//!
//! Use it through `pravel-validation`, which re-exports it. The generated code refers to `::pravel_validation`.

mod rules;
mod serde_names;
#[cfg(test)]
mod tests;
mod validate;

use proc_macro::TokenStream;

/// Implements `Validate` from the rules on the fields (the decorators of `class-validator`).
///
/// ```
/// use pravel_validation::Validate as _;
/// # use pravel_validation_macros::Validate;
///
/// #[derive(Validate)]
/// struct OrderItemDto {
///     #[min(1)]
///     #[max(1000)]
///     quantity: i64,
/// }
///
/// #[derive(Validate)]
/// #[validate_by(|order| order.country != "VN" || order.contact.is_some(), "contact is needed in VN")]
/// struct CreateOrderDto {
///     #[matches("^[A-Z]{2}$", message = "country must be two capital letters")]
///     country: String,
///     #[array_min_size(1)]
///     items: Vec<OrderItemDto>,
///     #[max_length(10, each)]
///     tags: Vec<String>,
///     #[is_email]
///     contact: Option<String>,
/// }
///
/// let order = CreateOrderDto {
///     country: "Vietnam".into(),
///     items: vec![OrderItemDto { quantity: 0 }],
///     tags: vec![],
///     contact: None,
/// };
/// assert_eq!(
///     order.validate(),
///     ["country must be two capital letters", "items.0.quantity must not be less than 1"],
/// );
/// ```
///
/// Each attribute is a method of the same name on `Property`: `#[min(1)]` on `quantity` becomes
/// `rules.property("quantity", &self.quantity).min(1)`. These are written differently:
///
/// | Written | Becomes |
/// |---|---|
/// | `#[min_length(2, each)]` | `rules.each(..).min_length(2)`: the rule is for the items of the list |
/// | `#[is_email(message = "..")]` | `.is_email().message("..")` |
/// | `#[matches("^a")]` | `.matches(&PATTERN)`, with `static PATTERN: Pattern = Pattern::new("^a");` |
/// | `#[array_unique(key)]` | `.array_unique_by(key)` |
/// | `#[validate_by(function, "..")]` on the struct | `rules.property("", self).validate_by(function, "..")` |
/// | `#[validate_by(function, "..")]` on a field | `rules.property(..).is_optional().validate_by(function, "..")` |
///
/// - `None` breaks no rule, and the function of `#[validate_by]` is not asked about it. This includes `None` items with
///   `each`. For a field whose type is a type parameter itself, the function is asked about every value.
/// - The rules of a field are checked from the bottom one to the top one, as in NestJS.
/// - A field whose type implements `Validate` is validated too, without an attribute, also inside the containers
///   below. `#[validate_nested]` makes it an error when the field is not `Validate`, and `#[validate_nested(skip)]`
///   leaves the field out.
/// - A field whose type has a type parameter needs one of these two, because the macro cannot tell whether it has rules.
/// - The messages use the names of the JSON: `rename`, `rename_all` and `flatten` of `#[serde(..)]` are read.
///
/// # Which containers are looked into
///
/// | Container | Path of a message |
/// |---|---|
/// | `Option<T>`, `Box<T>`, `Arc<T>` | that of the field |
/// | `Vec<T>`, `[T; N]`, `VecDeque<T>`, `BTreeSet<T>`, `Box<[T]>`, `Arc<[T]>` | with the index: `items.0.quantity` |
/// | `HashSet<T>` | that of the field; the messages are sorted |
/// | `HashMap<K, T>`, `BTreeMap<K, T>` where `K: Display` | with the key: `prices.EUR.amount` |
/// | the same maps where `K` has no `Display` | with the position of the entry: `prices.0.amount` |
///
/// They can be inside one another, with one limit: a map whose key has no `Display` is found as the field itself and
/// inside `Option`, `Box`, `Arc`, `Vec`, `[T; N]`, `[T]` and `VecDeque`, but not as the value of another map
/// or in a set. The position in a `HashMap` depends on its hasher, so implement `Display` for the key when a client
/// reads the path. The keys of a map are never validated.
///
/// **Not looked into, and nothing says so:**
///
/// - any other container, such as a tuple, `Rc`, `Cow`, `LinkedList`, `BinaryHeap`, `Mutex` or `RwLock`;
/// - a map whose key has no `Display`, inside another map or a set;
/// - a type without `Validate` that contains one with rules: derive `Validate` for the outer type too.
///
/// With `#[validate_nested]` on the field, each of these does not compile. Neither does a map whose key has no
/// `Display`, which is validated without the attribute.
#[proc_macro_derive(
    Validate,
    attributes(
        serde,
        is_not_empty,
        min_length,
        max_length,
        length,
        is_email,
        is_url,
        is_uuid,
        matches,
        is_in,
        min,
        max,
        is_positive,
        array_not_empty,
        array_min_size,
        array_max_size,
        array_unique,
        validate_by,
        validate_nested,
        // Known only to say that the type of the field does it.
        is_string,
        is_int,
        is_number,
        is_boolean,
        is_array,
        is_enum,
        is_optional
    )
)]
pub fn validate(item: TokenStream) -> TokenStream {
    validate::expand(item.into()).into()
}
