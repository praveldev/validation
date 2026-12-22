//! End to end: a handler that takes a type with rules answers 400 with the list of messages (PV-R7). The rules are
//! written by hand, so that the test is about them and not about the derive.

// The lint exempts `#[test]` functions only, not their helpers.
#![allow(clippy::unwrap_used)]

use pravel::{Value, prelude::*};
use pravel_testing::{Test, request};
use pravel_validation::{Pattern, Rules, Validate};
use serde::Deserialize;
use serde_json::json;

/// One product of a new order.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderItemDto {
    /// Id of the product.
    pub product_id: i64,
    /// Number of pieces.
    pub quantity: i64,
}

impl Validate for OrderItemDto {
    /// Checks the quantity.
    fn validate(&self) -> Vec<String> {
        let mut rules = Rules::new();
        rules.property("quantity", &self.quantity).max(1000).min(1);
        rules.finish()
    }
}

/// A new order: the macro-free form of the spec.
#[derive(Deserialize)]
pub struct CreateOrderDto {
    /// Two capital letters.
    pub country: String,
    /// What is ordered.
    pub items: Vec<OrderItemDto>,
    /// Whom to ask.
    pub contact: Option<String>,
}

impl Validate for CreateOrderDto {
    /// Checks the country, the items and the contact.
    fn validate(&self) -> Vec<String> {
        static COUNTRY: Pattern = Pattern::new("^[A-Z]{2}$");
        let mut rules = Rules::new();
        rules
            .property("country", &self.country)
            .matches(&COUNTRY)
            .message("country must be two capital letters");
        rules
            .property("items", &self.items)
            .array_unique_by(|item| item.product_id)
            .array_max_size(50)
            .array_min_size(1);
        rules.nested("items", &self.items);
        rules.property("contact", &self.contact).is_email();
        rules.finish()
    }
}

/// Takes orders.
#[controller("orders")]
impl OrdersController {
    /// Answers with the number of items of a valid order.
    #[post]
    async fn create(dto: CreateOrderDto) -> String {
        dto.items.len().to_string()
    }
}

/// The application of the test.
#[module(controllers = [OrdersController])]
pub struct AppModule;

/// Posts `body` to the application and returns the status and the text of the reply.
async fn post(body: Value) -> (u16, String) {
    let module = Test::create_testing_module::<AppModule>()
        .compile()
        .await
        .unwrap();
    let mut app = module.create_application();
    app.init().await.unwrap();
    let reply = request(&app)
        .post("/orders")
        .json(body)
        .send()
        .await
        .unwrap();
    (reply.status.as_u16(), reply.text())
}

/// A broken order answers 400 with every message, in the order of the rules.
#[tokio::test]
async fn a_broken_order_is_refused() {
    let item = json!({ "productId": 1, "quantity": 0 });
    let (status, text) =
        post(json!({ "country": "vn", "items": [item, item], "contact": "a@b" })).await;
    assert_eq!(status, 400);
    assert_eq!(
        serde_json::from_str::<Value>(&text).unwrap(),
        json!({
            "statusCode": 400,
            "message": [
                "country must be two capital letters",
                "All items's elements must be unique",
                "items.0.quantity must not be less than 1",
                "items.1.quantity must not be less than 1",
                "contact must be an email",
            ],
            "error": "Bad Request",
        })
    );
}

/// A valid order reaches the handler.
#[tokio::test]
async fn a_valid_order_passes() {
    let body = json!({ "country": "VN", "items": [{ "productId": 1, "quantity": 2 }] });
    let (status, text) = post(body).await;
    assert_eq!((status, text.as_str()), (201, "1"));
}

/// A value of the wrong type fails before the rules run, with the message of `DeserializePipe` alone (VA-11).
#[tokio::test]
async fn a_wrong_type_fails_before_the_rules() {
    let body = json!({ "country": "vn", "items": "none" });
    let (status, text) = post(body).await;
    assert_eq!(status, 400);
    assert!(text.contains("items: invalid type"), "{text}");
    assert!(!text.contains("two capital letters"), "{text}");
}
