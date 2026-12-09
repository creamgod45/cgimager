use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use syn::{Attribute, ImplItem, ItemImpl, LitStr, Path, parse_macro_input, parse_quote};

struct ComponentOptions {
    alias: LitStr,
    mode: Path,
    referers: Vec<LitStr>,
}

struct MethodOptions {
    name: syn::Ident,
    validate_with: Option<Path>,
    authorize_with: Option<Path>,
}

/// Generates the static `LinkerComponent` implementation for an inherent impl.
///
/// The impl accepts `#[computable]` methods and optional callbacks declared as
/// `#[computable(validate_with = validate_name, authorize_with = authorize_name)]`.
#[proc_macro_attribute]
pub fn linker_component(attributes: TokenStream, item: TokenStream) -> TokenStream {
    let mut implementation = parse_macro_input!(item as ItemImpl);
    match expand(attributes.into(), &mut implementation) {
        Ok(expanded) => expanded.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

/// Marks an inherent method as callable through Linker. The enclosing
/// `#[linker_component]` macro consumes this marker and generates dispatch.
#[proc_macro_attribute]
pub fn computable(_: TokenStream, item: TokenStream) -> TokenStream {
    item
}

fn expand(
    attributes: proc_macro2::TokenStream,
    implementation: &mut ItemImpl,
) -> syn::Result<proc_macro2::TokenStream> {
    if implementation.trait_.is_some() || !implementation.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            implementation,
            "linker_component expects a non-generic inherent impl",
        ));
    }
    let options = parse_component_options(attributes)?;
    if !valid_alias(&options.alias.value()) {
        return Err(syn::Error::new(options.alias.span(), "alias must be lower camelCase"));
    }
    let self_ty = &implementation.self_ty;
    let mut methods = Vec::new();
    let mut has_mount = false;
    let mut has_booted = false;

    for item in &mut implementation.items {
        let ImplItem::Fn(method) = item else {
            continue;
        };
        has_mount |= method.sig.ident == "mount";
        has_booted |= method.sig.ident == "booted";
        let Some(index) = method.attrs.iter().position(|attr| {
            attr.path()
                .segments
                .last()
                .is_some_and(|segment| segment.ident == "computable")
        }) else {
            continue;
        };
        let attr = method.attrs.remove(index);
        let (validate_with, authorize_with) = parse_method_options(&attr)?;
        if method.sig.asyncness.is_none() {
            return Err(syn::Error::new_spanned(&method.sig, "computable methods must be async"));
        }
        if !method.sig.generics.params.is_empty() {
            return Err(syn::Error::new_spanned(
                &method.sig,
                "computable methods cannot be generic",
            ));
        }
        if !valid_method(&method.sig.ident.to_string()) {
            return Err(syn::Error::new_spanned(
                &method.sig.ident,
                "computable method names must be alphanumeric and start with a letter",
            ));
        }
        methods.push(MethodOptions {
            name: method.sig.ident.clone(),
            validate_with,
            authorize_with,
        });
    }

    if methods.is_empty() {
        return Err(syn::Error::new_spanned(
            implementation,
            "linker_component requires at least one #[computable] method",
        ));
    }

    let alias = options.alias;
    let mode = options.mode;
    let referers = options.referers;
    let names: Vec<_> = methods.iter().map(|method| method.name.to_string()).collect();
    let call_arms = methods.iter().map(|method| {
        let name = &method.name;
        let name_text = name.to_string();
        let validation = method.validate_with.as_ref().map(|validator| {
            quote! {
                let args = match self.#validator(context, args).await? {
                    ::cg_component::runtime::linker::LinkerValidation::Valid(args) => args,
                    ::cg_component::runtime::linker::LinkerValidation::Invalid(response) => return Ok(response),
                };
            }
        });
        let authorization = method.authorize_with.as_ref().map(|authorize| {
            quote! {
                if let Some(response) = self.#authorize(context, &args).await? {
                    return Ok(response);
                }
            }
        });
        quote! {
            #name_text => {
                #authorization
                #validation
                self.#name(context, args).await
            }
        }
    });
    let mount = has_mount.then(|| {
        quote! {
            async fn mount(
                &mut self,
                context: &::cg_component::runtime::linker::LinkerContext,
                params: &::cg_component::runtime::linker::Args,
            ) -> ::laravel::Result<()> {
                self.mount(context, params).await
            }
        }
    });
    let booted = has_booted.then(|| {
        quote! {
            fn booted(&mut self, context: &::cg_component::runtime::linker::LinkerContext) {
                self.booted(context)
            }
        }
    });
    Ok(quote! {
        #implementation

        impl ::cg_component::runtime::linker::LinkerComponent for #self_ty {
            const ALIAS: &'static str = #alias;
            const MODE: ::cg_component::runtime::linker::LinkerMode = #mode;
            const METHODS: &'static [&'static str] = &[#(#names),*];
            const ALLOWS_REFERER_URLS: &'static [&'static str] = &[#(#referers),*];

            #mount
            #booted

            async fn call(
                &mut self,
                context: &::cg_component::runtime::linker::LinkerContext,
                method: &str,
                args: ::cg_component::runtime::linker::Args,
            ) -> ::laravel::Result<::cg_component::runtime::linker::LinkerResponse> {
                match method {
                    #(#call_arms,)*
                    _ => Ok(::cg_component::runtime::linker::LinkerResponse::policy(
                        ::cg_component::runtime::linker::messages::UNKNOWN_METHOD,
                    )),
                }
            }
        }
    })
}

fn valid_alias(alias: &str) -> bool {
    alias.len() <= 64
        && alias.chars().next().is_some_and(|first| first.is_ascii_lowercase())
        && alias.chars().all(|character| character.is_ascii_alphanumeric())
}

fn valid_method(method: &str) -> bool {
    method.len() <= 64
        && method.chars().next().is_some_and(|first| first.is_ascii_alphabetic())
        && method.chars().all(|character| character.is_ascii_alphanumeric())
}

fn parse_component_options(attributes: proc_macro2::TokenStream) -> syn::Result<ComponentOptions> {
    let mut alias = None;
    let mut mode = None;
    let mut referers = Vec::new();
    let parser = syn::meta::parser(|meta| {
        if meta.path.is_ident("alias") {
            alias = Some(meta.value()?.parse::<LitStr>()?);
        } else if meta.path.is_ident("mode") {
            let value = meta.value()?.parse::<LitStr>()?;
            mode = Some(match value.value().as_str() {
                "stateful" => parse_quote!(::cg_component::runtime::linker::LinkerMode::Stateful),
                "stateless" => parse_quote!(::cg_component::runtime::linker::LinkerMode::Stateless),
                _ => return Err(meta.error("mode must be \"stateful\" or \"stateless\"")),
            });
        } else if meta.path.is_ident("referer") {
            referers.push(meta.value()?.parse::<LitStr>()?);
        } else {
            return Err(meta.error("expected alias, mode, or referer"));
        }
        Ok(())
    });
    syn::parse::Parser::parse2(parser, attributes)?;
    Ok(ComponentOptions {
        alias: alias.ok_or_else(|| syn::Error::new(Span::call_site(), "missing alias = \"...\""))?,
        mode: mode.unwrap_or_else(|| parse_quote!(::cg_component::runtime::linker::LinkerMode::Stateful)),
        referers,
    })
}

fn parse_method_options(attribute: &Attribute) -> syn::Result<(Option<Path>, Option<Path>)> {
    let mut validate_with = None;
    let mut authorize_with = None;
    attribute.parse_nested_meta(|meta| {
        if meta.path.is_ident("validate_with") {
            validate_with = Some(meta.value()?.parse::<Path>()?);
        } else if meta.path.is_ident("authorize_with") {
            authorize_with = Some(meta.value()?.parse::<Path>()?);
        } else {
            return Err(meta.error("expected validate_with or authorize_with"));
        }
        Ok(())
    })?;
    Ok((validate_with, authorize_with))
}
