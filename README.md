![Pravel Validation: rules for a DTO, as attributes on its fields](assets/banner.png)

# Pravel Validation

[![CI](https://github.com/praveldev/validation/actions/workflows/ci.yml/badge.svg)](https://github.com/praveldev/validation/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](Cargo.toml)

> **Status: in development and not ready for production.** `pravel-validation` is an extension of [Pravel](https://github.com/praveldev/pravel), a Rust framework with the structure of NestJS. It is not on crates.io, and its API may change before 1.0.

Every Rust block on this page compiles and runs as a doctest.

## Built-in pipes

NestJS:

```ts
@Get()
findAll(
  @Query('page', new DefaultValuePipe(1), ParseIntPipe) page: number,
  @Query('ids', new ParseArrayPipe({ items: Number, separator: ',' })) ids: number[],
) {}
```

pravel:

```rust
use pravel::prelude::*;
use pravel_testing::{Test, request};

/// Serves `/cats`.
#[controller("cats")]
impl CatsController {
    /// A missing `page` is 1. The ids are split at commas and read as numbers.
    #[get]
    pub async fn find_all(#[query("page", DefaultValuePipe::new(1), ParseIntPipe)] page: i64,
        #[query("ids", ParseArrayPipe::new().items::<i64>())] ids: Vec<i64>,
    ) -> String {
        format!("page {page}, ids {ids:?}")
    }
}

/// The application.
#[module(controllers = [CatsController])]
pub struct AppModule;

/// The default fills a gap, and the array is read from a text.
#[pravel::main]
async fn main() -> Result<(), AppError> {
    let module = Test::create_testing_module::<AppModule>().compile().await?;
    let mut app = module.create_application();
    app.init().await?;
    let agent = request(&app);
    let answer = agent.get("/cats?ids=1,2").send().await.unwrap();
    assert_eq!(answer.text(), "page 1, ids [1, 2]");
    let answer = agent.get("/cats?page=3&ids=4").send().await.unwrap();
    assert_eq!(answer.text(), "page 3, ids [4]");
    assert_eq!(agent.get("/cats").send().await.unwrap().status, StatusCode::BAD_REQUEST);
    app.close().await
}
```

| NestJS | pravel |
|---|---|
| `ParseIntPipe` | `ParseIntPipe`, or a parameter of type `i64` |
| `ParseBoolPipe` | `ParseBoolPipe`, or a parameter of type `bool` |
| `ParseFloatPipe` | A parameter of type `f64` |
| `ParseEnumPipe` | A parameter whose type is an `enum` with `#[derive(Deserialize)]` |
| `ParseUUIDPipe` | A parameter of type `uuid::Uuid`, with the `serde` feature of the `uuid` crate |
| `DefaultValuePipe(v)` | `DefaultValuePipe::new(v)`, before a parsing pipe |
| `ParseArrayPipe({ items, separator, optional })` | `ParseArrayPipe::new()`, with `.items::<T>()`, `.separator(";")` and `.optional()` |
| `ValidationPipe` | `ValidationPipe::<T>::new()`: it decodes like `DeserializePipe` and then calls `T::validate`. A parameter of a type with `impl Validate` gets it without being written, see [below](#class-transformer-and-class-validator) |

A typed parameter does the work of the parse pipes, and `DeserializePipe` is the conversion that `#[body]` and the others use. Both answer 400 with the message of the decoder, such as `id: invalid digit found in string`, not with the text of NestJS.

Differences:

- `DefaultValuePipe` replaces a value that is missing, which is `null` in pravel. `0`, `false` and `""` pass. Put it before the parsing pipe: the output of the last pipe is what the handler gets.
- `ParseArrayPipe::new()` gives a `Value`, an array of the strings; with `.items::<T>()` it gives a `Vec<T>`. A string is split at the separator and only the whole string is trimmed. The first element that does not fit stops it, with its index: `[2] invalid digit found in string`.
- With `.optional()`, a missing value gives an empty `Vec` for `items::<T>()`, not `undefined`. For `Option<Vec<T>>`, use `ParseArrayPipe::new().optional()` and `DeserializePipe::<Option<Vec<T>>>::new()`.
- A default that cannot be turned into JSON, such as a map with keys that are not strings, becomes `null`, and a warning is logged. NestJS has no such case.
- There is no `exceptionFactory`, `errorHttpStatusCode`, `stopAtFirstError: false` or `ParseFilePipe`. The decoder reports the first mistake only.

## Deriving the rules

`pravel-validation` writes `impl Validate` from attributes named as the decorators of `class-validator`.

```toml
pravel-validation = { git = "https://github.com/praveldev/validation" }
```

NestJS:

```ts
export class CreateOrderDto {
  @IsNotEmpty({ message: 'customer is required' }) customer: string;
  @ArrayNotEmpty() @ValidateNested({ each: true }) @Type(() => Item) items: Item[];
}
```

pravel:

```rust
use pravel::prelude::*;
use pravel_validation::Validate;
use serde::Deserialize;

/// One line of an order.
#[derive(Deserialize, Validate)]
pub struct Item {
    /// At least one.
    #[min(1)]
    pub quantity: u32,
}

/// Body of a new order.
#[derive(Deserialize, Validate)]
pub struct CreateOrderDto {
    /// Not empty.
    #[is_not_empty(message = "customer is required")]
    pub customer: String,
    /// At least one item, each validated.
    #[array_not_empty]
    pub items: Vec<Item>,
}

/// Breaks two rules.
fn main() {
    let order = CreateOrderDto { customer: String::new(), items: vec![Item { quantity: 0 }] };
    let messages = order.validate();
    assert_eq!(messages, ["customer is required", "items.0.quantity must not be less than 1"]);
}
```

Without the derive, the same rules are calls:

```rust
use pravel::prelude::*;
use pravel_validation::Rules;

/// Body of a new order.
struct CreateOrderDto {
    customer: String,
}

impl Validate for CreateOrderDto {
    /// Lists the broken rules.
    fn validate(&self) -> Vec<String> {
        let mut rules = Rules::new();
        rules.property("customer", &self.customer).is_not_empty().message("customer is required");
        rules.finish()
    }
}

/// Breaks the rule.
fn main() {
    let order = CreateOrderDto { customer: String::new() };
    assert_eq!(order.validate(), ["customer is required"]);
}
```

| Kind | Attributes |
|---|---|
| Text | `is_not_empty`, `min_length(n)`, `max_length(n)`, `length(a, b)`, `is_email`, `is_url`, `is_uuid`, `matches("regex")`, `is_in(..)` |
| Numbers | `min(n)`, `max(n)`, `is_positive` |
| Lists | `array_not_empty`, `array_min_size(n)`, `array_max_size(n)`, `array_unique`; `each` applies a rule to every item |
| Your own | `validate_by(function, "message")`, on a field or on the struct |
| Nesting | `validate_nested`, `validate_nested(skip)` |

Every rule takes `message = ".."`. `is_string`, `is_int`, `is_optional` and the like are compile errors that say what to write: the type of the field says it already.

A field whose type implements `Validate` is validated without an attribute, also inside these containers:

| Container | Path of a message |
|---|---|
| `Option<T>`, `Box<T>`, `Arc<T>` | that of the field |
| `Vec<T>`, `[T; N]`, `VecDeque<T>`, `BTreeSet<T>`, `Box<[T]>`, `Arc<[T]>` | with the index: `items.0.quantity` |
| `HashSet<T>` | that of the field; the messages are sorted |
| `HashMap<K, T>`, `BTreeMap<K, T>` where `K: Display` | with the key: `prices.EUR.amount` |
| the same maps where `K` has no `Display` | with the position of the entry: `prices.0.amount` |

The position in a `HashMap` changes with its hasher, so implement `Display` for the key when a client reads the path. The keys of a map are never validated.

**Not looked into, and nothing says so:**

- **any other container, such as a tuple, `Rc`, `Cow`, `LinkedList`, `BinaryHeap`, `Mutex`, `RwLock` or a reference;**
- **a map whose key has no `Display`, inside another map or a set;**
- **a type without `Validate` that contains one with rules: derive `Validate` for the outer type too.**

With `#[validate_nested]` on the field, each of these stops the build.

**A whole parameter of a handler that is a map whose key has no `Display`, or a `Vec` of such maps, is not validated by itself.** Put it in a field of a DTO.

The rules are not written into an [OpenAPI](https://github.com/praveldev/openapi) document. There are no validation groups and no asynchronous validators: those are not supported yet.

## class-transformer and class-validator

NestJS:

```ts
export class CreateCatDto {
  @Expose({ name: 'full_name' }) name: string;
  @Transform(({ value }) => value.trim()) nickname: string;
  @Exclude({ toPlainOnly: true }) password: string;
  @Type(() => Address) address: Address;
  @IsOptional() note?: string;
}

app.useGlobalPipes(new ValidationPipe({ whitelist: true, forbidNonWhitelisted: true, transform: true }));
```

pravel has no `class-transformer`. The shape of a DTO is its type, and serde attributes describe the rest:

```rust
use pravel::prelude::*;
use pravel_testing::{Test, request};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::json;

/// Trims the text while it is read (`@Transform(({ value }) => value.trim())`).
fn trim<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(String::deserialize(deserializer)?.trim().to_owned())
}

/// A nested object. The field type says which class it is (`@Type(() => Address)`).
#[derive(Serialize, Deserialize)]
pub struct Address {
    city: String,
}

/// Body of `POST /cats`, and what the route answers.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatDto {
    /// `@Expose({ name: 'full_name' })`
    #[serde(rename = "full_name")]
    name: String,
    /// `@Transform`
    #[serde(deserialize_with = "trim")]
    nickname: String,
    /// `@Exclude({ toPlainOnly: true })`: it is read, and never written.
    #[serde(skip_serializing)]
    password: String,
    address: Address,
    /// A value that may be missing: `@IsOptional()`.
    note: Option<String>,
    /// A default for a missing value.
    #[serde(default)]
    lives: u8,
}

/// What an administrator sees (`groups: ['admin']`). There are no groups: a struct is one view.
#[derive(Serialize)]
pub struct CatForAdmin {
    name: String,
    password_hash: String,
}

/// What everybody else sees.
#[derive(Serialize)]
pub struct CatForUser {
    name: String,
}

impl From<CatForAdmin> for CatForUser {
    /// Keeps what everybody may see.
    fn from(cat: CatForAdmin) -> Self {
        Self { name: cat.name }
    }
}

/// Serves `/cats`.
#[controller("cats")]
impl CatsController {
    /// Answers the cat that it received.
    #[post]
    pub async fn create(dto: CatDto) -> CatDto {
        dto
    }
}

/// The application.
#[module(controllers = [CatsController])]
pub struct AppModule;

/// Checks each attribute, in the route and with serde alone.
#[pravel::main]
async fn main() -> Result<(), AppError> {
    // `plainToInstance` and `instanceToPlain`.
    let plain = json!({ "full_name": "Tom", "nickname": " tommy ", "password": "x", "address": { "city": "Paris" } });
    let cat: CatDto = serde_json::from_value(plain.clone()).unwrap();
    assert_eq!(cat.nickname, "tommy");
    let written = serde_json::to_value(&cat).unwrap();
    assert_eq!(written["full_name"], "Tom");
    assert!(written.get("password").is_none());
    assert_eq!(written["lives"], 0);
    assert_eq!(written["note"], json!(null));

    // `whitelist: true`: an unknown property of a struct without `deny_unknown_fields` is dropped.
    let loose: Address = serde_json::from_value(json!({ "city": "Paris", "zip": 75001 })).unwrap();
    assert_eq!(loose.city, "Paris");

    // Groups: one struct for each view.
    let admin = CatForAdmin { name: "Tom".to_owned(), password_hash: "h".to_owned() };
    let view = serde_json::to_value(CatForUser::from(admin)).unwrap();
    assert_eq!(view, json!({ "name": "Tom" }));

    // In a route, `forbidNonWhitelisted: true` is `deny_unknown_fields`: the answer is 400.
    let module = Test::create_testing_module::<AppModule>().compile().await?;
    let mut app = module.create_application();
    app.init().await?;
    let agent = request(&app);
    let created = agent.post("/cats").json(plain.clone()).send().await.unwrap();
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(created.json::<serde_json::Value>().unwrap()["nickname"], "tommy");
    let mut extra = plain;
    extra["admin"] = json!(true);
    let refused = agent.post("/cats").json(extra).send().await.unwrap();
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    assert!(refused.text().contains("unknown field `admin`"));
    app.close().await
}
```

What stands in for each part of the two packages:

| NestJS | pravel |
|---|---|
| `plainToInstance(Cls, plain)` | `serde_json::from_value::<Cls>(plain)`. A parameter of the handler, and `DeserializePipe::<Cls>::new()`, do it for you |
| `instanceToPlain(obj)` | `serde_json::to_value(&obj)`. A handler's return value is written the same way |
| `@Expose({ name })` | `#[serde(rename = "name")]`; `#[serde(rename_all = "camelCase")]` for the whole struct |
| `@Exclude()` | `#[serde(skip)]`. For one direction, `skip_serializing` (`toPlainOnly`) or `skip_deserializing` (`toClassOnly`) |
| `@Transform(fn)` | `#[serde(deserialize_with = "fn")]` and `serialize_with = "fn"` |
| `@Type(() => Cls)` | The type of the field. There is nothing to declare |
| `whitelist: true` | The default of serde: a property that the struct does not have is dropped |
| `forbidNonWhitelisted: true` | `#[serde(deny_unknown_fields)]`, which answers 400 |
| `groups` | No equivalent. Write one struct for each view and convert with `From` |
| `transform: true` | Always: the handler gets the typed value |
| `@IsString()`, `@IsInt()`, `@IsEnum()` | The type of the field |
| `@IsOptional()` | `Option<T>`; for a default, `#[serde(default)]` |
| `@MinLength()`, `@IsEmail()` and the other rules | [`#[derive(Validate)]`](#deriving-the-rules), or code in `impl Validate for Cls`, as the validation recipe does |
| `@ValidateNested()` | The derive does it. In a `validate` written by hand, call that of the nested value: pravel calls only the parent |

Differences:

- Types are checked before the handler runs, and a rule is code. A DTO that you build in your own code is not checked: only a parameter, `ValidationPipe`, or a call of yours applies the rules.
- A type mistake names the field and reports only the first one, in the words of serde. Broken rules are all listed, in the body of NestJS: `{"statusCode": 400, "message": [..], "error": "Bad Request"}`.
- A parameter is validated when its type implements `Validate`, which is decided at compile time: a type without it costs nothing. `Option<T>` and `Vec<T>` of such a type are validated too, and a `Vec` puts `[0] ` before the message of an item, as `ParseArrayPipe` does.
- With a pipe of your own, `#[body(MyPipe)]`, only that pipe runs: add `ValidationPipe::<T>::new()` to the list to get both.
- There are no validation groups and none of the options of `ValidationPipe` beyond what the table shows.
- A `None` is written as `null`. Add `#[serde(skip_serializing_if = "Option::is_none")]` to leave the field out.

## For AI assistants

[skills/pravel-validation](skills/pravel-validation/SKILL.md) is an agent skill: one file with what an assistant needs to use this crate. Copy the folder to `.claude/skills/` of your project, or to the place where your tool looks for skills. Its Rust blocks run as tests. [AGENTS.md](AGENTS.md) is for assistants that work on this repository.

## Contributing

Issues and pull requests are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md). Report a vulnerability in private, as [SECURITY.md](SECURITY.md) describes. What changed is in the [changelog](CHANGELOG.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in `pravel-validation` by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
