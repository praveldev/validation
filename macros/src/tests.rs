//! Unit tests of `#[derive(Validate)]` on token streams.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::{ImplItem, Item, parse_quote};

use crate::validate::expand;

/// Returns the body of the `validate` that the derive writes for `input`.
fn body(input: TokenStream) -> String {
    let output: syn::File = syn::parse2(expand(input)).unwrap();
    let Some(Item::Impl(block)) = output.items.first() else {
        panic!("no impl");
    };
    let Some(ImplItem::Fn(method)) = block.items.first() else {
        panic!("no method");
    };
    method.block.to_token_stream().to_string()
}

/// Returns the messages of the compile errors that the derive writes for `input`.
fn errors(input: TokenStream) -> Vec<String> {
    let output: syn::File = syn::parse2(expand(input)).unwrap();
    let macros = output.items.iter().filter_map(|item| match item {
        Item::Macro(one) => Some(one),
        _ => None,
    });
    macros
        .map(|one| one.mac.parse_body::<syn::LitStr>().unwrap().value())
        .collect()
}

/// The derive writes the macro-free form of the spec (2.5): the bottom attribute first, each pattern in a `static`,
/// and the validation of the field by its own type after its rules.
#[test]
fn the_expansion_is_the_form_by_hand() {
    let written = body(quote! {
        pub struct CreateOrderDto {
            #[matches("^[A-Z]{2}$", message = "country must be two capital letters")]
            pub country: String,
            #[array_min_size(1)]
            #[array_max_size(50)]
            #[array_unique(|item| item.product_id)]
            pub items: Vec<OrderItemDto>,
            #[is_email]
            pub contact: Option<String>,
        }
    });
    let by_hand: syn::Block = parse_quote! {{
        #[allow(unused_imports)]
        use ::pravel_validation::__private::{DetectNested as _, DetectNumbered as _, NotOptional as _, SkipNested as _};
        static __PRAVEL_PATTERN_1: ::pravel_validation::Pattern =
            ::pravel_validation::Pattern::new("^[A-Z]{2}$");
        let mut __pravel_rules = ::pravel_validation::Rules::new();
        __pravel_rules.property("country", &self.country)
            .matches(&__PRAVEL_PATTERN_1)
            .message("country must be two capital letters");
        (&&&::pravel_validation::__private::NestedProbe(&self.country))
            .__pravel_nested(&mut __pravel_rules, "country");
        __pravel_rules.property("items", &self.items)
            .array_unique_by(|item| item.product_id)
            .array_max_size(50)
            .array_min_size(1);
        (&&&::pravel_validation::__private::NestedProbe(&self.items))
            .__pravel_nested(&mut __pravel_rules, "items");
        __pravel_rules.property("contact", &self.contact).is_email();
        (&&&::pravel_validation::__private::NestedProbe(&self.contact))
            .__pravel_nested(&mut __pravel_rules, "contact");
        __pravel_rules.finish()
    }};
    assert_eq!(written, by_hand.to_token_stream().to_string());
}

/// Rules for the items start with `each`, `is_in` takes a slice, `validate_nested` names the type, `skip` writes
/// nothing, and the rules of the struct come last.
#[test]
fn each_nested_and_the_rules_of_the_struct() {
    let written = body(quote! {
        #[validate_by(first, "one")]
        #[validate_by(second, "two")]
        struct Tags {
            #[is_not_empty]
            #[is_in(["a", "b"], each)]
            #[array_unique]
            tags: Vec<String>,
            #[validate_nested]
            main: Tag,
            #[validate_nested(skip)]
            other: Tag,
        }
    });
    let by_hand: syn::Block = parse_quote! {{
        #[allow(unused_imports)]
        use ::pravel_validation::__private::{DetectNested as _, DetectNumbered as _, NotOptional as _, SkipNested as _};
        let mut __pravel_rules = ::pravel_validation::Rules::new();
        __pravel_rules.property("tags", &self.tags).array_unique();
        __pravel_rules.each("tags", &self.tags).is_in(&["a", "b"]);
        __pravel_rules.property("tags", &self.tags).is_not_empty();
        (&&&::pravel_validation::__private::NestedProbe(&self.tags))
            .__pravel_nested(&mut __pravel_rules, "tags");
        __pravel_rules.nested::<Tag>("main", &self.main);
        __pravel_rules.property("", self)
            .validate_by(second, "two")
            .validate_by(first, "one");
        __pravel_rules.finish()
    }};
    assert_eq!(written, by_hand.to_token_stream().to_string());
}

/// VA-3: a function on a field comes after `is_optional`, once for each statement.
#[test]
fn a_function_comes_after_is_optional() {
    let written = body(quote! {
        struct Dto {
            #[validate_by(even, "all even", each)]
            #[validate_by(short, "short")]
            #[array_not_empty]
            #[validate_nested(skip)]
            list: Option<Vec<u8>>,
        }
    });
    let calls = quote! {
        __pravel_rules.property("list", &self.list)
            .is_optional()
            .array_not_empty()
            .validate_by(short, "short");
        __pravel_rules.each("list", &self.list).is_optional().validate_by(even, "all even");
    };
    assert!(written.contains(&calls.to_string()), "{written}");
}

/// VA-2 and VA-6: the names are those of serde, and a flattened field has none.
#[test]
fn names_come_from_serde() {
    let cases = [
        ("lowercase", "page_size"),
        ("UPPERCASE", "PAGE_SIZE"),
        ("PascalCase", "PageSize"),
        ("camelCase", "pageSize"),
        ("snake_case", "page_size"),
        ("SCREAMING_SNAKE_CASE", "PAGE_SIZE"),
        ("kebab-case", "page-size"),
        ("SCREAMING-KEBAB-CASE", "PAGE-SIZE"),
    ];
    for (rule, name) in cases {
        let written = body(quote! {
            #[serde(deny_unknown_fields, rename_all = #rule)]
            struct Query {
                #[min(1)]
                page_size: u32,
            }
        });
        let call = quote!(.property(#name, &self.page_size)).to_string();
        assert!(written.contains(&call), "{rule}: {written}");
    }
    let written = body(quote! {
        #[serde(rename_all(serialize = "UPPERCASE", deserialize = "camelCase"))]
        struct Query {
            #[serde(default, rename = "q")]
            #[min(1)]
            text: u32,
            #[serde(rename(serialize = "out", deserialize = "in"), skip_serializing_if = "skip")]
            #[min(1)]
            r#type: u32,
            #[serde(flatten)]
            page_size: Page,
            #[min(1)]
            r#match: u32,
        }
    });
    for call in [
        quote!(.property("q", &self.text)),
        quote!(.property("in", &self.r#type)),
        quote!(.__pravel_nested(&mut __pravel_rules, "")),
        quote!(.property("match", &self.r#match)),
    ] {
        assert!(written.contains(&call.to_string()), "{call}: {written}");
    }
}

/// All mistakes are reported together, and the body is then empty.
#[test]
fn mistakes_are_reported_together() {
    let input = quote! {
        struct Signup {
            #[is_string]
            #[min_length]
            name: String,
            #[is_optional]
            nick: Option<String>,
        }
    };
    assert_eq!(
        errors(input.clone()),
        [
            "the type of the field says this already. Remove `#[is_string]`",
            "`#[min_length]` takes a number: `#[min_length(8)]`",
            "write `Option<..>` as the type and remove `#[is_optional]`",
        ]
    );
    assert_eq!(body(input), quote!({ ::std::vec::Vec::new() }).to_string());
}

/// VA-X5: a type that names a parameter needs a decision, also deep inside; `PhantomData` does not.
#[test]
fn a_type_with_a_parameter_needs_a_decision() {
    let input = quote! {
        struct Page<'a, T, const N: usize> {
            items: Vec<(u8, T)>,
            raw: [u8; N],
            marker: ::std::marker::PhantomData<T>,
            name: &'a str,
        }
    };
    let messages = errors(input);
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages[0].starts_with("pravel cannot tell whether `T` has rules."));
    assert!(messages[1].starts_with("pravel cannot tell whether `N` has rules."));
}
