//! The `crate = "..."` argument: the path to `problem_details_fine` in the generated code.

use proc_macro2::{Span, TokenStream};
use quote::ToTokens;
use syn::{LitStr, Path, meta::ParseNestedMeta, parse_quote};

/// Reads `crate = "<path>"` into `slot`.
pub(crate) fn parse(meta: &ParseNestedMeta, slot: &mut Option<Path>) -> syn::Result<()> {
    if slot.is_some() {
        return Err(meta.error("`crate` is already set"));
    }
    let lit: LitStr = meta.value()?.parse()?;
    let path = lit.parse::<Path>().map_err(|_| {
        syn::Error::new_spanned(
            &lit,
            "`crate` must be a path, for example `crate = \"::my_crate::problem_details_fine\"`",
        )
    })?;
    *slot = Some(path);
    Ok(())
}

/// Returns the `crate` argument, or `::problem_details_fine` if it is absent.
pub(crate) fn or_default(path: Option<Path>) -> Path {
    path.unwrap_or_else(|| parse_quote!(::problem_details_fine))
}

/// Returns the path with each token at `span`. In `quote_spanned!`, an interpolated path keeps its own span. Without
/// this, an error in the generated code would point at the attribute instead of at `span`.
pub(crate) fn respan(path: &Path, span: Span) -> TokenStream {
    path.to_token_stream()
        .into_iter()
        .map(|mut token| {
            token.set_span(span);
            token
        })
        .collect()
}
