//! The names of fields in the JSON, from the attributes of serde.

use syn::{Attribute, Ident, LitStr, Token, ext::IdentExt, meta::ParseNestedMeta};

/// What `#[serde(..)]` says about the names of a struct or a field.
#[derive(Default)]
pub struct Names {
    /// `rename = ".."`.
    rename: Option<String>,
    /// `rename_all = ".."`.
    rename_all: Option<String>,
    /// `flatten`.
    is_flat: bool,
}

impl Names {
    /// Reads the attributes. A mistake in them is left to serde, which reports it.
    pub fn read(attributes: &[Attribute]) -> Self {
        let mut names = Self::default();
        for attribute in attributes.iter().filter(|one| one.path().is_ident("serde")) {
            let _ = attribute.parse_nested_meta(|meta| names.read_entry(&meta));
        }
        names
    }

    /// Reads one entry of `#[serde(..)]`. Fails when it cannot be read.
    fn read_entry(&mut self, meta: &ParseNestedMeta) -> syn::Result<()> {
        if meta.path.is_ident("rename") {
            self.rename = read_name(meta)?.or(self.rename.take());
        } else if meta.path.is_ident("rename_all") {
            self.rename_all = read_name(meta)?.or(self.rename_all.take());
        } else if meta.path.is_ident("flatten") {
            self.is_flat = true;
        } else if meta.input.peek(Token![=]) {
            meta.value()?.parse::<syn::Expr>()?;
        } else if meta.input.peek(syn::token::Paren) {
            // Such as `bound(..)`.
            meta.input.parse::<proc_macro2::Group>()?;
        }
        Ok(())
    }

    /// Returns the name of `field` in the JSON, which is empty for a flattened one. `self` is what the field says, and
    /// `class` what the struct says.
    pub fn of_field(&self, field: &Ident, class: &Self) -> String {
        if self.is_flat {
            return String::new();
        }
        if let Some(name) = &self.rename {
            return name.clone();
        }
        let name = field.unraw().to_string();
        match class.rename_all.as_deref() {
            Some("UPPERCASE" | "SCREAMING_SNAKE_CASE") => name.to_ascii_uppercase(),
            Some("PascalCase") => pascal_case(&name),
            Some("camelCase") => {
                let mut name = pascal_case(&name);
                if let Some(first) = name.get_mut(..1) {
                    first.make_ascii_lowercase();
                }
                name
            }
            Some("kebab-case") => name.replace('_', "-"),
            Some("SCREAMING-KEBAB-CASE") => name.to_ascii_uppercase().replace('_', "-"),
            _ => name,
        }
    }
}

/// Reads `= "name"`, or `(serialize = "a", deserialize = "b")`, of which the second one counts. Fails when it is
/// neither.
fn read_name(meta: &ParseNestedMeta) -> syn::Result<Option<String>> {
    if meta.input.peek(Token![=]) {
        return Ok(Some(meta.value()?.parse::<LitStr>()?.value()));
    }
    let mut name = None;
    meta.parse_nested_meta(|side| {
        let value = side.value()?.parse::<LitStr>()?.value();
        if side.path.is_ident("deserialize") {
            name = Some(value);
        }
        Ok(())
    })?;
    Ok(name)
}

/// Converts `product_id` to `ProductId`, as serde does.
fn pascal_case(name: &str) -> String {
    let mut pascal = String::with_capacity(name.len());
    let mut starts_word = true;
    for character in name.chars() {
        if character == '_' {
            starts_word = true;
        } else if std::mem::take(&mut starts_word) {
            pascal.push(character.to_ascii_uppercase());
        } else {
            pascal.push(character);
        }
    }
    pascal
}
