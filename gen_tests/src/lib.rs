use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Expr, ExprRange, RangeLimits};

#[proc_macro]
pub fn gen_tests(input: TokenStream) -> TokenStream {
    let range = parse_macro_input!(input as ExprRange);

    expand(range)
        .unwrap_or_else(|e| e.into_compile_error().into())
        .into()
}

fn parse_bound(
    expr: Option<&Expr>,
    range: &ExprRange,
    name: &str,
) -> syn::Result<usize> {
    let expr = expr.ok_or_else(|| {
        syn::Error::new_spanned(range, format!("missing {name}"))
    })?;

    if let Expr::Lit(lit) = expr {
        if let syn::Lit::Int(n) = &lit.lit {
            return n.base10_parse();
        }
    }

    Err(syn::Error::new_spanned(expr, "expected integer literal"))
}

fn expand(range: ExprRange) -> syn::Result<proc_macro2::TokenStream> {
    let start = parse_bound(range.start.as_deref(), &range, "start")?;
    let end = parse_bound(range.end.as_deref(), &range, "end")?;

    let numbers = match range.limits {
        RangeLimits::HalfOpen(_) => generate(start..end),
        RangeLimits::Closed(_) => generate(start..=end),
    };

    Ok(numbers)
}

fn generate(range: impl Iterator<Item = usize>) -> proc_macro2::TokenStream {
    let functions = range.map(|n| {
        let name = format_ident!("test{}", n);
        quote! {
		#[test]
		fn #name() {
			assert!(!is_prime(#n))	
		}
	}
    });

    quote! { #(#functions)* }
}
