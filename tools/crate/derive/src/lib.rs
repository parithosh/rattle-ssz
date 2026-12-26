//! `#[derive(Encode, Decode, TreeHash)]` for rattle-ssz-client.
//!
//! The derived code names the traits as `ssz::…` and `tree_hash::…`, so a crate that uses it needs both names in scope;
//! rattle-ssz-client says how. The attributes are those of `ethereum_ssz_derive` and `tree_hash_derive`:
//!
//! | On | Attribute | Meaning |
//! |---|---|---|
//! | A struct | `ssz(struct_behaviour = "container")` | The default |
//! | | `ssz(struct_behaviour = "transparent")` | Encoded as its one field that isn't skipped. `TreeHash` has no such attribute, as in `tree_hash_derive` |
//! | | `tree_hash(struct_behaviour = "progressive_container", active_fields(1, 0, 1))` | Hashed as EIP-7495 has it |
//! | An enum | `ssz(enum_behaviour = "transparent")`, and the same for `tree_hash` | Encoded and hashed as the value in it. Decoding takes the first variant that accepts the bytes |
//! | | `"union"`, `"compatible_union"` | A selector and the value; a compatible union names each variant's with `ssz(selector = "1")` |
//! | | `ssz(enum_behaviour = "tag")` | One byte, for variants with no value |
//! | A field | `ssz(skip_serializing, skip_deserializing)`, `tree_hash(skip_hashing)` | Left out, or taken from `Default` |
//! | | `ssz(with = "module")` | `module::encode` and `module::decode` do the work |
//!
//! NOT PROVED: the code that these macros write. It visits the fields in order, each with its own type, and calls
//! rattle-ssz-client, whose documentation says what is proved below it.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use std::collections::HashSet;
use syn::spanned::Spanned;
use syn::{Attribute, Data, DataEnum, DeriveInput, Error, Fields, Ident, Index, Lit, Member, Result, Token, Type, parse_macro_input};

const MAX_UNION_SELECTOR: u8 = 127;

#[proc_macro_derive(Encode, attributes(ssz))]
pub fn encode(input: TokenStream) -> TokenStream { run(parse_macro_input!(input as DeriveInput), derive_encode) }

#[proc_macro_derive(Decode, attributes(ssz))]
pub fn decode(input: TokenStream) -> TokenStream { run(parse_macro_input!(input as DeriveInput), derive_decode) }

#[proc_macro_derive(TreeHash, attributes(tree_hash))]
pub fn tree_hash(input: TokenStream) -> TokenStream { run(parse_macro_input!(input as DeriveInput), derive_tree_hash) }

fn run(item: DeriveInput, derive: fn(&DeriveInput) -> Result<Tokens>) -> TokenStream {
    derive(&item).unwrap_or_else(|e| e.to_compile_error()).into()
}

/// What the attributes `name(…)` on an item, field or variant say.
#[derive(Default)]
struct Opts {
    struct_behaviour: Option<String>,
    enum_behaviour: Option<String>,
    active_fields: Option<Vec<bool>>,
    with: Option<Ident>,
    selector: Option<u8>,
    skip: HashSet<String>,
}

/// `strict` refuses a key that isn't known. A variant's attributes aren't strict: each crate reads the other's.
fn opts(attrs: &[Attribute], name: &str, strict: bool) -> Result<Opts> {
    let mut o = Opts::default();
    let mut seen = false;
    for attr in attrs.iter().filter(|a| a.path().is_ident(name)) {
        if seen { return Err(Error::new(attr.span(), format!("more than one `{name}` attribute"))); }
        seen = true;
        attr.parse_nested_meta(|meta| {
            let key = meta.path.get_ident().map(|i| i.to_string()).unwrap_or_default();
            if key == "active_fields" {
                let list;
                syn::parenthesized!(list in meta.input);
                let bits = list.parse_terminated(syn::LitInt::parse_any, Token![,])?;
                let bits: Vec<bool> = bits.iter().map(|b| match b.base10_digits() {
                    "0" => Ok(false),
                    "1" => Ok(true),
                    _ => Err(Error::new(b.span(), "an active field is 0 or 1")),
                }).collect::<Result<_>>()?;
                if bits.is_empty() || bits.len() > 256 { return Err(meta.error("active_fields takes 1 to 256 fields")); }
                if bits.last() == Some(&false) { return Err(meta.error("the last active field must be 1")); }
                o.active_fields = Some(bits);
                return Ok(());
            }
            if !meta.input.peek(Token![=]) {
                if strict && !["skip_serializing", "skip_deserializing", "skip_hashing"].contains(&key.as_str()) {
                    return Err(meta.error(format!("unknown `{name}` attribute")));
                }
                o.skip.insert(key);
                return Ok(());
            }
            let value: Lit = meta.value()?.parse()?;
            let text = match &value { Lit::Str(s) => s.value(), Lit::Int(i) => i.base10_digits().to_string(), Lit::Bool(b) => b.value.to_string(), _ => return Err(meta.error("a string was expected")) };
            match key.as_str() {
                "struct_behaviour" => o.struct_behaviour = Some(text),
                "enum_behaviour" => o.enum_behaviour = Some(text),
                "with" => o.with = Some(Ident::new(&text, value.span())),
                "selector" => o.selector = Some(text.parse().map_err(|_| meta.error("a selector is an integer in 1..=127"))?),
                "skip_serializing" | "skip_deserializing" | "skip_hashing" => { if text == "true" { o.skip.insert(key); } }
                _ if strict => return Err(meta.error(format!("unknown `{name}` attribute"))),
                _ => {}
            }
            Ok(())
        })?;
    }
    Ok(o)
}

trait ParseAny { fn parse_any(input: syn::parse::ParseStream) -> Result<syn::LitInt>; }
impl ParseAny for syn::LitInt { fn parse_any(input: syn::parse::ParseStream) -> Result<syn::LitInt> { input.parse() } }

/// A struct's field: how to name it, its type, and its attributes.
struct Field<'a> { member: Member, var: Ident, ty: &'a Type, opts: Opts }

fn fields<'a>(fields: &'a Fields, name: &str) -> Result<Vec<Field<'a>>> {
    fields.iter().enumerate().map(|(i, f)| Ok(Field {
        member: match &f.ident { Some(x) => Member::Named(x.clone()), None => Member::Unnamed(Index::from(i)) },
        var: format_ident!("__field_{i}"),
        ty: &f.ty,
        opts: opts(&f.attrs, name, true)?,
    })).collect()
}

/// An enum's variants with one value each: their paths and types.
fn variants(item: &DeriveInput, data: &DataEnum) -> Result<Vec<(Tokens, Type)>> {
    if data.variants.is_empty() { return Err(Error::new(item.span(), "an enum with no variants has no SSZ form")); }
    let name = &item.ident;
    data.variants.iter().map(|v| match &v.fields {
        Fields::Unnamed(f) if f.unnamed.len() == 1 => { let x = &v.ident; Ok((quote!(#name::#x), f.unnamed[0].ty.clone())) }
        _ => Err(Error::new(v.span(), "each variant needs exactly one unnamed field")),
    }).collect()
}

/// The variants' selectors: in order from 0, or for a compatible union those that the attributes name.
fn selectors(data: &DataEnum, compatible: bool) -> Result<Vec<u8>> {
    let mut seen = HashSet::new();
    data.variants.iter().enumerate().map(|(i, v)| {
        let (a, b) = (opts(&v.attrs, "ssz", false)?.selector, opts(&v.attrs, "tree_hash", false)?.selector);
        if a.is_some() && b.is_some() && a != b { return Err(Error::new(v.span(), "the `ssz` and `tree_hash` selectors differ")); }
        let named = a.or(b);
        if !compatible {
            if named.is_some() { return Err(Error::new(v.span(), "only a compatible union names its selectors")); }
            return u8::try_from(i).ok().filter(|s| *s <= MAX_UNION_SELECTOR).ok_or_else(|| Error::new(v.span(), "too many variants"));
        }
        let s = named.ok_or_else(|| Error::new(v.span(), "a compatible union's variant needs a selector"))?;
        if s == 0 || s > MAX_UNION_SELECTOR { return Err(Error::new(v.span(), "a selector is in 1..=127")); }
        if !seen.insert(s) { return Err(Error::new(v.span(), "two variants have this selector")); }
        Ok(s)
    }).collect()
}

/// What an item is encoded as.
enum Shape<'a> { Container(&'a Fields), Transparent(&'a Fields), Enum(&'a DataEnum, String) }

fn shape<'a>(item: &'a DeriveInput) -> Result<Shape<'a>> {
    let o = opts(&item.attrs, "ssz", true)?;
    match &item.data {
        Data::Struct(s) => {
            if o.enum_behaviour.is_some() { return Err(Error::new(item.span(), "`enum_behaviour` on a struct")); }
            match o.struct_behaviour.as_deref() {
                None | Some("container") => match &s.fields {
                    Fields::Named(_) => Ok(Shape::Container(&s.fields)),
                    _ => Err(Error::new(item.span(), "a container needs named fields")),
                },
                Some("transparent") => Ok(Shape::Transparent(&s.fields)),
                Some(x) => Err(Error::new(item.span(), format!("unknown struct behaviour `{x}`"))),
            }
        }
        Data::Enum(e) => {
            if o.struct_behaviour.is_some() { return Err(Error::new(item.span(), "`struct_behaviour` on an enum")); }
            match o.enum_behaviour.as_deref() {
                Some(b @ ("union" | "transparent" | "tag" | "compatible_union")) => Ok(Shape::Enum(e, b.to_string())),
                _ => Err(Error::new(item.span(), "an enum needs `ssz(enum_behaviour = …)`: \"transparent\", \"union\", \"tag\" or \"compatible_union\"")),
            }
        }
        Data::Union(_) => Err(Error::new(item.span(), "Rust unions have no SSZ form")),
    }
}

fn implement(item: &DeriveInput, of: Tokens, body: Tokens) -> Tokens {
    let name = &item.ident;
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
    quote! { impl #impl_generics #of for #name #ty_generics #where_clause { #body } }
}

/// The variants of a tag, which have no values.
fn tags(item: &DeriveInput, data: &DataEnum) -> Result<Vec<Tokens>> {
    let name = &item.ident;
    if data.variants.is_empty() { return Err(Error::new(item.span(), "an enum with no variants has no SSZ form")); }
    data.variants.iter().map(|v| {
        if !v.fields.is_empty() { return Err(Error::new(v.span(), "a tag's variants have no fields")); }
        let x = &v.ident;
        Ok(quote!(#name::#x))
    }).collect()
}

/// The one field that a transparent struct stands for.
fn only<'a, 'b>(item: &DeriveInput, fields: &'b [Field<'a>], skip: &str) -> Result<&'b Field<'a>> {
    let mut kept = fields.iter().filter(|f| !f.opts.skip.contains(skip));
    match (kept.next(), kept.next()) {
        (Some(f), None) => Ok(f),
        _ => Err(Error::new(item.span(), "a transparent struct has exactly one field that isn't skipped")),
    }
}

/// `is_ssz_fixed_len` and `ssz_fixed_len` of a container of these fields.
fn lengths(of: &Tokens, fixed: &[Tokens], widths: &[Tokens]) -> Tokens {
    quote! {
        #[inline]
        fn is_ssz_fixed_len() -> bool { true #(&& #fixed)* }
        #[inline]
        fn ssz_fixed_len() -> usize {
            if <Self as #of>::is_ssz_fixed_len() { 0usize #(+ #widths)* } else { ssz::BYTES_PER_LENGTH_OFFSET }
        }
    }
}

fn derive_encode(item: &DeriveInput) -> Result<Tokens> {
    let of = quote!(ssz::Encode);
    let body = match shape(item)? {
        Shape::Container(f) => {
            let kept: Vec<_> = fields(f, "ssz")?.into_iter().filter(|f| !f.opts.skip.contains("skip_serializing")).collect();
            let (mut fixed, mut widths, mut sizes, mut appends) = (vec![], vec![], vec![], vec![]);
            for Field { member, ty, opts, .. } in &kept {
                if let Some(m) = &opts.with {
                    fixed.push(quote!(#m::encode::is_ssz_fixed_len()));
                    widths.push(quote!(#m::encode::ssz_fixed_len()));
                    sizes.push(quote!(#m::encode::ssz_bytes_len(&self.#member)));
                    appends.push(quote!(#m::encode::ssz_append(&self.#member, __buf)));
                } else {
                    fixed.push(quote!(<#ty as ssz::Encode>::is_ssz_fixed_len()));
                    widths.push(quote!(<#ty as ssz::Encode>::ssz_fixed_len()));
                    sizes.push(quote!(<#ty as ssz::Encode>::ssz_bytes_len(&self.#member)));
                    appends.push(quote!(<#ty as ssz::Encode>::ssz_append(&self.#member, __buf)));
                }
            }
            let lengths = lengths(&of, &fixed, &widths);
            // Only a type with a fixed length is asked for this.
            let put = kept.iter().all(|f| f.opts.with.is_none()).then(|| {
                let (members, types): (Vec<_>, Vec<_>) = kept.iter().map(|f| (&f.member, f.ty)).unzip();
                quote! {
                    fn ssz_put(&self, __out: &mut [u8]) {
                        let __rest = __out;
                        #(let (__field, __rest) = __rest.split_at_mut(#widths);
                          <#types as ssz::Encode>::ssz_put(&self.#members, __field);)*
                        assert!(__rest.is_empty());
                    }
                }
            });
            quote! {
                #lengths
                #put
                fn ssz_bytes_len(&self) -> usize { 0usize #(+ #widths + if #fixed { 0 } else { #sizes })* }
                fn ssz_append(&self, __buf: &mut Vec<u8>) {
                    let mut __encoder = ssz::ContainerEncoder::new(__buf);
                    #(__encoder.field(#fixed, |__buf| #appends);)*
                    #(__encoder.body(#fixed, |__buf| #appends);)*
                }
            }
        }
        Shape::Transparent(f) => {
            let f = fields(f, "ssz")?;
            let Field { member, ty, .. } = only(item, &f, "skip_serializing")?;
            quote! {
                fn is_ssz_fixed_len() -> bool { <#ty as ssz::Encode>::is_ssz_fixed_len() }
                fn ssz_fixed_len() -> usize { <#ty as ssz::Encode>::ssz_fixed_len() }
                fn ssz_bytes_len(&self) -> usize { <#ty as ssz::Encode>::ssz_bytes_len(&self.#member) }
                fn ssz_append(&self, __buf: &mut Vec<u8>) { <#ty as ssz::Encode>::ssz_append(&self.#member, __buf) }
                fn ssz_put(&self, __out: &mut [u8]) { <#ty as ssz::Encode>::ssz_put(&self.#member, __out) }
            }
        }
        Shape::Enum(e, behaviour) if behaviour == "tag" => {
            let (tags, selectors) = (tags(item, e)?, selectors(e, false)?);
            quote! {
                fn is_ssz_fixed_len() -> bool { true }
                fn ssz_fixed_len() -> usize { 1 }
                fn ssz_bytes_len(&self) -> usize { 1 }
                fn ssz_append(&self, __buf: &mut Vec<u8>) { __buf.push(match self { #(#tags => #selectors),* }) }
            }
        }
        Shape::Enum(e, behaviour) => {
            let (paths, types): (Vec<_>, Vec<_>) = variants(item, e)?.into_iter().unzip();
            if behaviour == "transparent" {
                quote! {
                    fn is_ssz_fixed_len() -> bool {
                        assert!(true #(&& !<#types as ssz::Encode>::is_ssz_fixed_len())*, "not all enum variants are variably-sized");
                        false
                    }
                    fn ssz_bytes_len(&self) -> usize { match self { #(#paths(x) => <#types as ssz::Encode>::ssz_bytes_len(x)),* } }
                    fn ssz_append(&self, __buf: &mut Vec<u8>) { match self { #(#paths(x) => <#types as ssz::Encode>::ssz_append(x, __buf)),* } }
                }
            } else {
                let selectors = selectors(e, behaviour == "compatible_union")?;
                quote! {
                    fn is_ssz_fixed_len() -> bool { false }
                    fn ssz_bytes_len(&self) -> usize { 1 + match self { #(#paths(x) => <#types as ssz::Encode>::ssz_bytes_len(x)),* } }
                    fn ssz_append(&self, __buf: &mut Vec<u8>) {
                        match self { #(#paths(x) => { __buf.push(#selectors); <#types as ssz::Encode>::ssz_append(x, __buf) })* }
                    }
                }
            }
        }
    };
    Ok(implement(item, of, body))
}

fn derive_decode(item: &DeriveInput) -> Result<Tokens> {
    let of = quote!(ssz::Decode);
    let result = quote!(::std::result::Result<Self, ssz::DecodeError>);
    let body = match shape(item)? {
        Shape::Container(f) => {
            let all = fields(f, "ssz")?;
            let (mut fixed, mut widths, mut in_place, mut from_parts, mut set) = (vec![], vec![], vec![], vec![], vec![]);
            for Field { member, var, ty, opts } in &all {
                set.push(quote!(#member: #var));
                if opts.skip.contains("skip_deserializing") {
                    in_place.push(quote!(let #var = <#ty as ::std::default::Default>::default();));
                    from_parts.push(quote!(let #var = <#ty as ::std::default::Default>::default();));
                    continue;
                }
                let (w, read) = match &opts.with {
                    Some(m) => {
                        fixed.push(quote!(#m::decode::is_ssz_fixed_len()));
                        (quote!(#m::decode::ssz_fixed_len()), quote!(#m::decode::from_ssz_bytes))
                    }
                    None => {
                        fixed.push(quote!(<#ty as ssz::Decode>::is_ssz_fixed_len()));
                        (quote!(<#ty as ssz::Decode>::ssz_fixed_len()), quote!(<#ty as ssz::Decode>::from_ssz_bytes))
                    }
                };
                in_place.push(quote!(let (__field, __bytes) = __bytes.split_at(#w); let #var = #read(__field)?;));
                from_parts.push(quote!(let #var = #read(__parts.next().expect("a part to each field"))?;));
                widths.push(w);
            }
            let lengths = lengths(&of, &fixed, &widths);
            quote! {
                #lengths
                fn from_ssz_bytes(__bytes: &[u8]) -> #result {
                    if <Self as ssz::Decode>::is_ssz_fixed_len() {
                        let __width = <Self as ssz::Decode>::ssz_fixed_len();
                        if __bytes.len() != __width {
                            return Err(ssz::DecodeError::InvalidByteLength { len: __bytes.len(), expected: __width });
                        }
                        #(#in_place)*
                        Ok(Self { #(#set),* })
                    } else {
                        let __widths = [#(if #fixed { Some(#widths) } else { None }),*];
                        let mut __parts = ssz::split_container(&__widths, __bytes)?.into_iter();
                        #(#from_parts)*
                        Ok(Self { #(#set),* })
                    }
                }
            }
        }
        Shape::Transparent(f) => {
            let all = fields(f, "ssz")?;
            let ty = only(item, &all, "skip_deserializing")?.ty;
            let set = all.iter().map(|Field { member, ty, opts, .. }| if opts.skip.contains("skip_deserializing") {
                quote!(#member: <#ty as ::std::default::Default>::default())
            } else {
                quote!(#member: <#ty as ssz::Decode>::from_ssz_bytes(__bytes)?)
            });
            quote! {
                fn is_ssz_fixed_len() -> bool { <#ty as ssz::Decode>::is_ssz_fixed_len() }
                fn ssz_fixed_len() -> usize { <#ty as ssz::Decode>::ssz_fixed_len() }
                fn from_ssz_bytes(__bytes: &[u8]) -> #result { Ok(Self { #(#set),* }) }
            }
        }
        Shape::Enum(e, behaviour) if behaviour == "tag" => {
            let (tags, selectors) = (tags(item, e)?, selectors(e, false)?);
            quote! {
                fn is_ssz_fixed_len() -> bool { true }
                fn ssz_fixed_len() -> usize { 1 }
                fn from_ssz_bytes(__bytes: &[u8]) -> #result {
                    let [__tag] = *__bytes else { return Err(ssz::DecodeError::InvalidByteLength { len: __bytes.len(), expected: 1 }); };
                    match __tag { #(#selectors => Ok(#tags),)* other => Err(ssz::DecodeError::UnionSelectorInvalid(other)) }
                }
            }
        }
        Shape::Enum(e, behaviour) => {
            let (paths, types): (Vec<_>, Vec<_>) = variants(item, e)?.into_iter().unzip();
            if behaviour == "transparent" {
                selectors(e, false)?;
                quote! {
                    fn is_ssz_fixed_len() -> bool { false }
                    fn from_ssz_bytes(__bytes: &[u8]) -> #result {
                        #(if let Ok(x) = <#types as ssz::Decode>::from_ssz_bytes(__bytes) { return Ok(#paths(x)); })*
                        Err(ssz::DecodeError::NoMatchingVariant)
                    }
                }
            } else {
                let selectors = selectors(e, behaviour == "compatible_union")?;
                quote! {
                    fn is_ssz_fixed_len() -> bool { false }
                    fn from_ssz_bytes(__bytes: &[u8]) -> #result {
                        let (__selector, __body) = ssz::split_union_bytes(__bytes)?;
                        match u8::from(__selector) {
                            #(#selectors => <#types as ssz::Decode>::from_ssz_bytes(__body).map(#paths),)*
                            other => Err(ssz::DecodeError::UnionSelectorInvalid(other)),
                        }
                    }
                }
            }
        }
    };
    Ok(implement(item, of, body))
}

fn derive_tree_hash(item: &DeriveInput) -> Result<Tokens> {
    let o = opts(&item.attrs, "tree_hash", true)?;
    let mut schema = quote!();
    let (kind, node) = match &item.data {
        Data::Struct(s) => {
            if o.enum_behaviour.is_some() { return Err(Error::new(item.span(), "`enum_behaviour` on a struct")); }
            let kept: Vec<_> = fields(&s.fields, "tree_hash")?.into_iter().filter(|f| !f.opts.skip.contains("skip_hashing")).collect();
            // A method call, as upstream's, so that a field can reach the trait through `Deref`.
            let field = |f: &Field| { let m = &f.member; quote!(self.#m.tree_hash_node(__hasher)) };
            let node = match (o.struct_behaviour.as_deref(), &o.active_fields) {
                (None | Some("container"), None) => {
                    let (nodes, n) = (kept.iter().map(field), kept.len());
                    // Only if the encoding surely has the same fields: no `ssz` attribute, and nothing skipped.
                    let plain = kept.len() == s.fields.len() && !item.attrs.iter().chain(s.fields.iter().flat_map(|f| &f.attrs)).any(|a| a.path().is_ident("ssz"));
                    if plain {
                        let types = kept.iter().map(|f| f.ty);
                        schema = quote! {
                            fn tree_hash_schema() -> ::std::option::Option<tree_hash::Schema> {
                                #[allow(unused_imports)]
                                use tree_hash::NoSchema as _;
                                Some(tree_hash::Schema::Container(::std::vec![#(tree_hash::SchemaOf::<#types>(::std::marker::PhantomData).schema()?),*]))
                            }
                        };
                    }
                    quote! { let __nodes = [#(#nodes),*]; __hasher.merkleize(&__nodes, #n) }
                }
                (Some("progressive_container"), Some(active)) => {
                    if active.iter().filter(|a| **a).count() != kept.len() {
                        return Err(Error::new(item.span(), format!("active_fields has {} active fields, and the struct {}", active.iter().filter(|a| **a).count(), kept.len())));
                    }
                    let mut next = kept.iter();
                    let nodes = active.iter().map(|a| if *a { field(next.next().unwrap()) } else { quote!(__hasher.leaf([0; 32])) });
                    let mut bits = [0u8; 32];
                    for (i, a) in active.iter().enumerate() { bits[i / 8] |= (*a as u8) << (i % 8); }
                    quote! {
                        let __nodes = [#(#nodes),*];
                        let __root = __hasher.progressive(&__nodes);
                        let __active = __hasher.leaf([#(#bits),*]);
                        __hasher.join(__root, __active)
                    }
                }
                (Some("progressive_container"), None) => return Err(Error::new(item.span(), "a progressive container needs `active_fields`")),
                (_, Some(_)) => return Err(Error::new(item.span(), "`active_fields` is for a progressive container")),
                (Some(x), _) => return Err(Error::new(item.span(), format!("unknown struct behaviour `{x}`"))),
            };
            (quote!(), node)
        }
        Data::Enum(e) => {
            if o.struct_behaviour.is_some() || o.active_fields.is_some() { return Err(Error::new(item.span(), "a struct's attribute on an enum")); }
            let (paths, types): (Vec<_>, Vec<_>) = variants(item, e)?.into_iter().unzip();
            let inner: Vec<_> = types.iter().map(|_| quote!(x.tree_hash_node(__hasher))).collect();
            match o.enum_behaviour.as_deref() {
                Some("transparent") => {
                    selectors(e, false)?;
                    (quote!(#(assert_eq!(<#types as tree_hash::TreeHash>::tree_hash_type(), tree_hash::TreeHashType::Container, "all variants must be of container type");)*),
                     quote!(match self { #(#paths(x) => #inner),* }))
                }
                Some(b @ ("union" | "compatible_union")) => {
                    let selectors = selectors(e, b == "compatible_union")?;
                    (quote!(), quote! {
                        let (__node, __selector): (_, usize) = match self { #(#paths(x) => (#inner, #selectors as usize)),* };
                        __hasher.mix_in_length(__node, __selector)
                    })
                }
                _ => return Err(Error::new(item.span(), "an enum needs `tree_hash(enum_behaviour = …)`: \"transparent\", \"union\" or \"compatible_union\"")),
            }
        }
        Data::Union(_) => return Err(Error::new(item.span(), "Rust unions have no SSZ form")),
    };
    Ok(implement(item, quote!(tree_hash::TreeHash), quote! {
        fn tree_hash_type() -> tree_hash::TreeHashType { #kind tree_hash::TreeHashType::Container }
        fn tree_hash_packed_encoding(&self) -> tree_hash::PackedEncoding { unreachable!("only basic types are packed") }
        fn tree_hash_packing_factor() -> usize { unreachable!("only basic types are packed") }
        fn tree_hash_root(&self) -> tree_hash::Hash256 {
            tree_hash::hash_root(::std::mem::size_of_val(self), |__hasher| <Self as tree_hash::TreeHash>::tree_hash_node(self, __hasher))
        }
        fn tree_hash_node(&self, __hasher: &mut tree_hash::Hasher) -> tree_hash::Node {
            #[allow(unused_imports)]
            use tree_hash::TreeHash as _;
            #node
        }
        #schema
    }))
}
