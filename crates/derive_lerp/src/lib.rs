use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(Lerp)]
pub fn derive_lerp(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = &input.ident;

    let syn::Data::Struct(data) = &input.data else {
        return syn::Error::new(Span::call_site(), "Only structs are supported")
            .into_compile_error()
            .into();
    };

    match &data.fields {
        syn::Fields::Named(fields) => {
            let fields = fields_from_named(fields);

            quote! {
                impl Lerp for #name {
                    fn lerp(start: &Self, end: &Self, t: f32) -> Self {
                        Self {
                            #(#fields),*
                        }
                    }
                };
            }
        }
        syn::Fields::Unnamed(fields) => {
            let fields = fields_from_unnamed(fields);

            quote! {
                impl Lerp for #name {
                    fn lerp(start: &Self, end: &Self, t: f32) -> Self {
                        Self ( #(#fields),* )
                    }
                };
            }
        }
        syn::Fields::Unit => quote! {
            impl Lerp for #name {
                fn lerp(start: &Self, end: &Self, t: f32) -> Self {
                    Self ()
                }
            };
        },
    }
    .into()
}

fn fields_from_named(fields: &syn::FieldsNamed) -> Vec<proc_macro2::TokenStream> {
    fields
        .named
        .iter()
        .map(|field| {
            let field_ident = field.ident.as_ref().unwrap();
            let field_ty = &field.ty;
            quote! { #field_ident: #field_ty::lerp(&start.#field_ident, &end.#field_ident, t) }
        })
        .collect::<Vec<_>>()
}

fn fields_from_unnamed(fields: &syn::FieldsUnnamed) -> Vec<proc_macro2::TokenStream> {
    fields
        .unnamed
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let field_ty = &field.ty;
            let index = syn::Index::from(index);
            quote! { #field_ty::lerp(&start.#index, &end.#index, t) }
        })
        .collect::<Vec<_>>()
}
