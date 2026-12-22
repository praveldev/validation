---
name: pravel-validation
description: "Validation for Pravel (Rust) DTOs, the counterpart of class-validator, ValidationPipe and class-transformer. Use when validating a request body or query, writing a DTO, or using parse and default pipes."
---

# pravel-validation

## Install

```toml
pravel = { git = "https://github.com/praveldev/pravel" }
pravel-validation = { git = "https://github.com/praveldev/validation" }
serde = { version = "1", features = ["derive"] }
```

Or `pravel add pravel-validation`. No features. Only the derive and `Rules` come from this crate: the `Validate` trait and the pipes are in `pravel`.

## Minimal example

```rust
use pravel::prelude::*;
use pravel_testing::{Test, request};
use pravel_validation::Validate;
use serde::Deserialize;
use serde_json::json;

/// One line of an order.
#[derive(Deserialize, Validate)]
pub struct Item {
    /// At least one.
    #[min(1)]
    pub quantity: u32,
}

/// Body of a new order.
#[derive(Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct CreateOrderDto {
    /// Not empty.
    #[is_not_empty(message = "customer is required")]
    pub customer: String,
    /// At least one item, each validated.
    #[array_not_empty]
    pub items: Vec<Item>,
}

/// Serves `/orders`.
#[controller("orders")]
impl OrdersController {
    /// Runs only for a body that keeps every rule.
    #[post]
    pub async fn create(order: CreateOrderDto) -> usize {
        order.items.len()
    }
}

/// The application.
#[module(controllers = [OrdersController])]
pub struct AppModule;

/// A body that breaks two rules is refused with both messages.
#[pravel::main]
async fn main() -> Result<(), AppError> {
    let module = Test::create_testing_module::<AppModule>().compile().await?;
    let mut app = module.create_application();
    app.init().await?;
    let body = json!({ "customer": "", "items": [{ "quantity": 0 }] });
    let refused = request(&app).post("/orders").json(body).send().await.unwrap();
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    assert!(refused.text().contains("customer is required"));
    assert!(refused.text().contains("items.0.quantity must not be less than 1"));
    app.close().await
}
```

A parameter whose type implements `Validate` is validated without any pipe. The refusal is `{"statusCode": 400, "message": [..], "error": "Bad Request"}`.

## Common tasks

| Kind | Attributes (each takes `message = ".."`) |
|---|---|
| Text | `is_not_empty`, `min_length(n)`, `max_length(n)`, `length(a, b)`, `is_email`, `is_url`, `is_uuid`, `matches("regex")`, `is_in(["red", "blue"])` |
| Numbers | `min(n)`, `max(n)`, `is_positive` |
| Lists | `array_not_empty`, `array_min_size(n)`, `array_max_size(n)`, `array_unique`, `array_unique(key_fn)` |
| Every item of a list | add `each`: `#[max_length(10, each)]` |
| Your own | `validate_by(function, "message")`, on a field or on the struct |
| Nesting | automatic; `validate_nested` requires it, `validate_nested(skip)` leaves it out |

| Need | Code |
|---|---|
| Optional field | `Option<T>`: `None` breaks no rule |
| Default | `#[serde(default)]` |
| Refuse unknown fields (`forbidNonWhitelisted`) | `#[serde(deny_unknown_fields)]`; without it they are dropped (`whitelist`) |
| Rename, exclude, transform | `#[serde(rename)]`, `#[serde(skip_serializing)]`, `#[serde(deserialize_with = "f")]` |
| Query default, then parse | `#[query("page", DefaultValuePipe::new(1), ParseIntPipe)] page: i64` |
| Comma-separated list | `#[query("ids", ParseArrayPipe::new().items::<i64>())] ids: Vec<i64>` (also `.separator(";")`, `.optional()`) |
| Check outside a request | `let messages = dto.validate();` |
| Rules by hand | `impl Validate` with `pravel_validation::Rules`: `rules.property("name", &self.name).is_not_empty(); rules.finish()` |

## Rules that are easy to get wrong

- A response type is written as it is: mark secrets `#[serde(skip_serializing)]` or return another struct.
- Rules run only for a handler parameter, `ValidationPipe`, or your own `validate()` call. A DTO you build in code is not checked.
- With a pipe of your own (`#[body(MyPipe)]`) only that pipe runs: add `ValidationPipe::<T>::new()` to the list.
- Not looked into, silently: tuples, `Rc`, `Cow`, `LinkedList`, `BinaryHeap`, `Mutex`, `RwLock`, references, and a type without `Validate` that contains one with rules. Derive `Validate` on the outer type; `#[validate_nested]` turns a miss into a build error.
- A parameter that is itself a map with a key without `Display`, or a `Vec` of such maps, is not validated: put it in a DTO field.
- A field whose type has a type parameter needs `validate_nested` or `validate_nested(skip)`.
- Map keys are never validated.
- A type mistake reports only the first field, in the words of serde; broken rules are all listed.
- In a `validate` written by hand, call `rules.nested("field", &self.field)` yourself.

## Testing

Unit: `assert_eq!(dto.validate(), ["customer is required"]);`. Route: `pravel-testing` as in the example.

## Do not

| NestJS habit | Write instead |
|---|---|
| `app.useGlobalPipes(new ValidationPipe(..))` | Nothing: typed parameters are validated |
| `@IsString()`, `@IsInt()`, `@IsEnum()`, `@IsOptional()` | The field type (`Option<T>`); these attributes do not compile |
| `@Type(() => Item)`, `transform: true` | The field type says it |
| `plainToInstance`, `instanceToPlain` | `serde_json::from_value`, `serde_json::to_value` |
| `groups` | One struct for each view, converted with `From` |

Not supported: validation groups, asynchronous validators, `exceptionFactory`, `errorHttpStatusCode`, `stopAtFirstError: false`, `ParseFilePipe`.
