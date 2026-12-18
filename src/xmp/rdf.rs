// SPDX-License-Identifier: GPL-3.0-or-later

//! The RDF walk: the XMP data model read from the tree the XML reader
//! gives, by the rules of XMP Part 1, §7.
//!
//! A packet is RDF in XML. Its properties lie in `rdf:Description`
//! elements inside one `rdf:RDF` element, which an `x:xmpmeta` element
//! and any other XML may surround (§7.3). The walk takes the first
//! `rdf:RDF` in the document, wherever it lies, and the toolkit's name
//! from the `x:xmpmeta` around it. Every `rdf:Description` directly
//! inside `rdf:RDF` adds its properties to the one set, in document order
//! (§7.4).
//!
//! A property is an attribute of an `rdf:Description`, a simple value, or
//! one of its child elements. An `rdf:type` attribute, here or as a field
//! or qualifier, is a URI, since RDF reads its value as one. The value of an element, whether a
//! property, a field of a structure or an item of an array, takes one of
//! these forms:
//!
//! - text alone is a simple value (§7.5), the text as written, white
//!   space included;
//! - an `rdf:resource` attribute and no content is a URI (§7.5);
//! - an `rdf:parseType="Resource"` attribute makes a structure of the
//!   element's own children (§7.9.2.3);
//! - attributes alone, with no content, make a structure of simple fields
//!   (§7.9.2.4);
//! - one `rdf:Description` element makes a structure of its attributes and
//!   its children (§7.6, §7.9.2.2);
//! - one `rdf:Bag`, `rdf:Seq` or `rdf:Alt` element makes an unordered,
//!   ordered or alternative array of its `rdf:li` children (§7.7).
//!
//! A field or an item takes any of these forms in turn, so values nest
//! as deep as the XML does. Qualifiers are read with them (§7.8):
//!
//! - an `xml:lang` attribute on the element gives its value a language,
//!   whatever the form;
//! - an `rdf:value` among a structure's fields makes its value the one
//!   read, and the other fields its qualifiers, in any of the structure's
//!   forms;
//! - a typed node is an element of another namespace where an
//!   `rdf:Description` may stand (§7.9.2.5). It is read as one, and its
//!   namespace URI and name, joined, become the value's `rdf:type`
//!   qualifier.
//!
//! Damage here has a smaller reach than in the XML. A property whose RDF
//! breaks XMP Part 1, §7, anywhere inside its value, is left out, and the
//! others stand. Such RDF includes `rdf:parseType="Literal"`, `rdf:ID`,
//! `rdf:nodeID`, `rdf:li` outside an array, and text beside an element.
//! Some names cost their property too (§6.2):
//!
//! - a name in the RDF namespace, which XMP forbids but for `rdf:type`;
//! - a name in the XML namespace;
//! - a name with no namespace, since an XMP name needs one.
//!
//! An `rdf:Description` that breaks §7.4 itself is left out with every
//! property it holds. It breaks it with text in it, an `xml:lang`, or an
//! RDF attribute other than `rdf:about` and `rdf:type`. A property
//! repeated in the packet is left out after its first, and so is a
//! repeated field or qualifier. An attribute with no namespace is not an
//! XMP name, and is ignored. So is an attribute of the XML namespace
//! other than `xml:lang`.
//!
//! The walk is a loop, never recursive. It counts every value it builds,
//! and stops with [`ErrorKind::LimitExceeded`] past
//! [`Limits::max_xmp_values`].
//!
//! [`ErrorKind::LimitExceeded`]: crate::ErrorKind::LimitExceeded

use std::collections::HashSet;

use super::{Xmp, XmpArrayKind, XmpForm, XmpProperty, XmpValue};
use crate::error::{Error, Result};
use crate::limits::Limits;
use crate::namespaces::{RDF, XML};
use crate::xmp::xml::{self, Attribute, Child, Children, Document, Element};

/// The namespace of the `x:xmpmeta` element (XMP Part 1, §7.3.3).
const XMP_META: &str = "adobe:ns:meta/";

/// The properties of the packet `document` holds, read under `limits`.
///
/// # Errors
///
/// [`Malformed`](crate::ErrorKind::Malformed) when the document holds no
/// `rdf:RDF` element; [`LimitExceeded`](crate::ErrorKind::LimitExceeded)
/// past [`Limits::max_xmp_values`].
pub(super) fn read(document: &Document<'_>, limits: &Limits) -> Result<Xmp> {
    let rdf = document
        .elements()
        .find(|element| element.is(RDF, "RDF"))
        .ok_or_else(|| {
            Error::malformed(
                "the XML holds no rdf:RDF element",
                at(document.root().offset()),
            )
        })?;
    let mut walk = Walk {
        values: 0,
        max: limits.max_xmp_values(),
        properties: Vec::new(),
        names: HashSet::new(),
        about: None,
    };
    for child in rdf.children() {
        if let Child::Element(description) = child
            && description.is(RDF, "Description")
        {
            walk.description(description)?;
        }
    }
    Ok(Xmp::assembled(walk.properties, toolkit(rdf), walk.about))
}

/// The `x:xmptk` attribute of the nearest `x:xmpmeta` element around
/// `rdf`; `None` when there is none, or it is empty.
fn toolkit(rdf: Element<'_>) -> Option<String> {
    let mut around = rdf.parent();
    while let Some(element) = around {
        if element.is(XMP_META, "xmpmeta") {
            return element
                .attribute(Some(XMP_META), "xmptk")
                .filter(|toolkit| !toolkit.is_empty())
                .map(str::to_owned);
        }
        around = element.parent();
    }
    None
}

/// A position in the packet as an error's byte offset.
fn at(position: usize) -> u64 {
    u64::try_from(position).unwrap_or(u64::MAX)
}

/// The walk over one packet's property set.
struct Walk<'d> {
    /// The values built so far, and the most allowed.
    values: u32,
    max: u32,
    properties: Vec<XmpProperty>,
    /// The name of each property in `properties`, to leave a repeat out.
    names: HashSet<(&'d str, &'d str)>,
    about: Option<String>,
}

impl<'d> Walk<'d> {
    /// Counts `value`, built from the element at `offset`, against the
    /// cap on values.
    fn count(&mut self, value: XmpValue, offset: usize) -> Result<XmpValue> {
        if self.values >= self.max {
            return Err(Error::limit(
                "the XMP packet gives more values than the limit",
                at(offset),
            ));
        }
        self.values += 1;
        Ok(value)
    }

    /// Adds the properties of a top-level `rdf:Description`, unless it
    /// breaks XMP Part 1, §7.4.
    fn description(&mut self, description: Element<'d>) -> Result<()> {
        if !is_property_set(description) {
            return Ok(());
        }
        for attribute in description.attributes() {
            match (attribute.namespace, attribute.local) {
                (Some(RDF), "about") => {
                    if self.about.is_none() && !attribute.value.is_empty() {
                        self.about = Some(attribute.value.to_owned());
                    }
                }
                (None | Some(XML), _) => {}
                (Some(namespace), local) => {
                    let value = self.count(attribute_value(attribute), description.offset())?;
                    self.add(namespace, local, value);
                }
            }
        }
        for child in description.children() {
            if let Child::Element(element) = child
                && let Some(namespace) = property_namespace(element)
                && let Some(value) = self.property(element)?
            {
                self.add(namespace, element.local(), value);
            }
        }
        Ok(())
    }

    /// Adds a property, unless the packet gave its name before.
    fn add(&mut self, namespace: &'d str, local: &'d str, value: XmpValue) {
        if self.names.insert((namespace, local)) {
            self.properties
                .push(XmpProperty::new(namespace, local, value));
        }
    }

    /// The value of a property element. `None` when it is left out: its
    /// RDF, or that of a value inside it, breaks XMP Part 1, §7.
    ///
    /// The walk goes down the value's elements without recursing. It keeps
    /// a stack of the structures and arrays still open. Each element is
    /// opened, and a value read whole goes to the structure or array that
    /// holds it. That one is read whole once its last child has gone to
    /// it.
    fn property(&mut self, element: Element<'d>) -> Result<Option<XmpValue>> {
        let mut open: Vec<Frame<'d>> = Vec::new();
        let mut next = Some(element);
        loop {
            let (element, value) = if let Some(element) = next.take() {
                match self.open(element)? {
                    Opened::Broken => return Ok(None),
                    Opened::Frame(frame) => {
                        open.push(frame);
                        continue;
                    }
                    Opened::Value(value) => (element, value),
                }
            } else {
                let Some(frame) = open.last_mut() else {
                    return Ok(None);
                };
                match frame.children.next() {
                    Some(Child::Text(run)) if xml::is_blank(run) => continue,
                    Some(Child::Text(_)) => return Ok(None),
                    Some(Child::Element(child)) if frame.allows(child) => {
                        next = Some(child);
                        continue;
                    }
                    Some(Child::Element(_)) => return Ok(None),
                    None => {
                        let Some(frame) = open.pop() else {
                            return Ok(None);
                        };
                        let element = frame.element;
                        let value = match frame.finish() {
                            None => return Ok(None),
                            Some(Finished::New(value)) => self.count(value, element.offset())?,
                            Some(Finished::Qualified(value)) => value,
                        };
                        (element, value)
                    }
                }
            };
            match open.last_mut() {
                None => return Ok(Some(value)),
                Some(frame) => {
                    if !frame.take(element, value) {
                        return Ok(None);
                    }
                }
            }
        }
    }

    /// What a property element holds, from its attributes and content.
    /// It is a value read whole, a structure or array whose elements are
    /// read next, or RDF that XMP Part 1 forbids.
    fn open(&mut self, element: Element<'d>) -> Result<Opened<'d>> {
        let offset = element.offset();
        let mut resource = None;
        let mut parse_type = None;
        let mut value = None;
        let mut language = None;
        let mut fields = Vec::new();
        for attribute in element.attributes() {
            match (attribute.namespace, attribute.local) {
                (Some(RDF), "resource") => resource = Some(attribute.value),
                (Some(RDF), "parseType") => parse_type = Some(attribute.value),
                (Some(RDF), "value") => value = Some(attribute.value),
                (Some(RDF), "type") => fields.push(attribute),
                (Some(RDF), _) => return Ok(Opened::Broken),
                (Some(XML), "lang") => language = Some(attribute.value),
                (None | Some(XML), _) => {}
                (Some(_), _) => fields.push(attribute),
            }
        }
        let mut first = None;
        let mut more = false;
        let mut text = String::new();
        for child in element.children() {
            match child {
                Child::Element(child) if first.is_none() => first = Some(child),
                Child::Element(_) => more = true,
                Child::Text(run) => text.push_str(run),
            }
        }
        let blank = xml::is_blank(&text);
        // The value's language, the one qualifier written as an attribute
        // of the element itself, whatever the form (section 7.8).
        let mut qualifiers = Vec::new();
        if let Some(language) = language {
            let language = self.count(XmpValue::simple(language), offset)?;
            qualifiers.push(XmpProperty::new(XML, "lang", language));
        }
        if let Some(parse_type) = parse_type {
            // A structure whose fields are the element's own children
            // (section 7.9.2.3); no field may be an attribute then.
            if parse_type != "Resource"
                || resource.is_some()
                || value.is_some()
                || !fields.is_empty()
            {
                return Ok(Opened::Broken);
            }
            let frame = Frame::fields(element, element.children(), qualifiers);
            return Ok(Opened::Frame(frame));
        }
        if let Some(uri) = resource {
            if value.is_some() || !fields.is_empty() || first.is_some() || !blank {
                return Ok(Opened::Broken);
            }
            let uri = XmpValue {
                form: XmpForm::Uri(uri.to_owned()),
                qualifiers,
            };
            return Ok(Opened::Value(self.count(uri, offset)?));
        }
        if value.is_some() || !fields.is_empty() {
            // Simple fields as attributes, with no content (section
            // 7.9.2.4): a structure, or with rdf:value, a value and its
            // qualifiers.
            if first.is_some() || !blank {
                return Ok(Opened::Broken);
            }
            let mut attributes = Vec::with_capacity(fields.len());
            for field in fields {
                let field_value = self.count(attribute_value(field), offset)?;
                let namespace = field.namespace.unwrap_or_default();
                attributes.push(XmpProperty::new(namespace, field.local, field_value));
            }
            let read = match value {
                Some(value) => {
                    qualifiers.extend(attributes);
                    XmpValue {
                        form: XmpForm::Simple(value.to_owned()),
                        qualifiers,
                    }
                }
                None => XmpValue {
                    form: XmpForm::Structure(attributes),
                    qualifiers,
                },
            };
            return Ok(Opened::Value(self.count(read, offset)?));
        }
        let Some(child) = first else {
            let simple = XmpValue {
                form: XmpForm::Simple(text),
                qualifiers,
            };
            return Ok(Opened::Value(self.count(simple, offset)?));
        };
        // One element and no text beside it: an array, a structure in an
        // rdf:Description, or a typed node (sections 7.6, 7.7, 7.9.2.5).
        if more || !blank {
            return Ok(Opened::Broken);
        }
        let kind = match (child.namespace(), child.local()) {
            (Some(RDF), "Bag") => XmpArrayKind::Unordered,
            (Some(RDF), "Seq") => XmpArrayKind::Ordered,
            (Some(RDF), "Alt") => XmpArrayKind::Alternative,
            (Some(RDF), "Description") => {
                return self.description_value(element, child, qualifiers);
            }
            // Any other RDF name breaks section 7, and a typed node needs a
            // namespace to name its type.
            (Some(RDF | XML) | None, _) => return Ok(Opened::Broken),
            (Some(namespace), local) => {
                let kind =
                    self.count(XmpValue::uri(format!("{namespace}{local}")), child.offset())?;
                qualifiers.push(XmpProperty::new(RDF, "type", kind));
                return self.description_value(element, child, qualifiers);
            }
        };
        let attributes_allowed =
            child
                .attributes()
                .all(|attribute| match (attribute.namespace, attribute.local) {
                    (None, _) => true,
                    (Some(XML), local) => local != "lang",
                    (Some(_), _) => false,
                });
        if !attributes_allowed {
            return Ok(Opened::Broken);
        }
        let frame = Frame::items(element, child.children(), kind, qualifiers);
        Ok(Opened::Frame(frame))
    }

    /// What an `rdf:Description` or a typed node inside a property element
    /// holds, with `qualifiers` already found.
    ///
    /// It is a structure of its attributes and child elements (sections
    /// 7.6 and 7.9.2.2). With an `rdf:value`, it is that value instead,
    /// with the others as its qualifiers (section 7.8).
    fn description_value(
        &mut self,
        element: Element<'d>,
        description: Element<'d>,
        qualifiers: Vec<XmpProperty>,
    ) -> Result<Opened<'d>> {
        let mut frame = Frame::fields(element, description.children(), qualifiers);
        for attribute in description.attributes() {
            match (attribute.namespace, attribute.local) {
                (Some(RDF), "value") => {
                    let value =
                        self.count(XmpValue::simple(attribute.value), description.offset())?;
                    frame.set_value(value);
                    continue;
                }
                (Some(RDF), "type") => {}
                // rdf:about, rdf:ID and rdf:nodeID have no place in a
                // value (section 7.4), nor xml:lang on rdf:Description
                // (section 7.8).
                (Some(RDF), _) | (Some(XML), "lang") => return Ok(Opened::Broken),
                (None | Some(XML), _) => continue,
                (Some(_), _) => {}
            }
            let value = self.count(attribute_value(attribute), description.offset())?;
            frame.add(
                attribute.namespace.unwrap_or_default(),
                attribute.local,
                value,
            );
        }
        Ok(Opened::Frame(frame))
    }
}

/// What [`Walk::open`] found in a property element.
enum Opened<'d> {
    /// A value read whole.
    Value(XmpValue),
    /// A structure or an array, whose elements the walk reads next.
    Frame(Frame<'d>),
    /// RDF that XMP Part 1 forbids: the property is left out.
    Broken,
}

/// What [`Frame::finish`] read.
enum Finished {
    /// A structure or an array: a value not counted yet.
    New(XmpValue),
    /// The `rdf:value` of a structure that only qualifies it, counted when
    /// it was read, with the structure's fields as its qualifiers.
    Qualified(XmpValue),
}

/// A structure or an array still being read.
struct Frame<'d> {
    /// The property, field or item element whose value this is.
    element: Element<'d>,
    /// The elements still to read: the fields, or the `rdf:li` items.
    children: Children<'d>,
    /// The qualifiers found before the content: the language, and the
    /// type of a typed node.
    qualifiers: Vec<XmpProperty>,
    kind: FrameKind<'d>,
}

enum FrameKind<'d> {
    Fields {
        fields: Vec<XmpProperty>,
        /// The name of each field, to leave a repeat out.
        names: HashSet<(&'d str, &'d str)>,
        /// The `rdf:value`, when the fields only qualify it.
        value: Option<XmpValue>,
        /// Whether a second `rdf:value` was found, which breaks section
        /// 7.8.
        values: bool,
    },
    Items {
        kind: XmpArrayKind,
        items: Vec<XmpValue>,
    },
}

impl<'d> Frame<'d> {
    fn fields(element: Element<'d>, children: Children<'d>, qualifiers: Vec<XmpProperty>) -> Self {
        Self {
            element,
            children,
            qualifiers,
            kind: FrameKind::Fields {
                fields: Vec::new(),
                names: HashSet::new(),
                value: None,
                values: false,
            },
        }
    }

    fn items(
        element: Element<'d>,
        children: Children<'d>,
        kind: XmpArrayKind,
        qualifiers: Vec<XmpProperty>,
    ) -> Self {
        Self {
            element,
            children,
            qualifiers,
            kind: FrameKind::Items {
                kind,
                items: Vec::new(),
            },
        }
    }

    /// Whether `child` may stand in this structure or array: a field whose
    /// name XMP allows or an `rdf:value`, or an `rdf:li` item.
    fn allows(&self, child: Element<'_>) -> bool {
        match self.kind {
            FrameKind::Fields { .. } => {
                property_namespace(child).is_some() || child.is(RDF, "value")
            }
            FrameKind::Items { .. } => child.is(RDF, "li"),
        }
    }

    /// Takes the value of `child`, one of this frame's elements; whether
    /// the RDF allows it. An `rdf:value` may have no qualifier of its own
    /// (section 7.8).
    fn take(&mut self, child: Element<'d>, value: XmpValue) -> bool {
        match &mut self.kind {
            FrameKind::Fields { .. } if child.is(RDF, "value") => {
                if !value.qualifiers.is_empty() {
                    return false;
                }
                self.set_value(value);
            }
            FrameKind::Fields { .. } => {
                self.add(child.namespace().unwrap_or_default(), child.local(), value);
            }
            FrameKind::Items { items, .. } => items.push(value),
        }
        true
    }

    /// Sets the `rdf:value` the fields qualify; a second one breaks the
    /// structure.
    fn set_value(&mut self, value: XmpValue) {
        if let FrameKind::Fields {
            value: slot,
            values,
            ..
        } = &mut self.kind
        {
            if slot.is_some() {
                *values = true;
            } else {
                *slot = Some(value);
            }
        }
    }

    /// Adds a field, unless the structure gave its name before.
    fn add(&mut self, namespace: &'d str, local: &'d str, value: XmpValue) {
        if let FrameKind::Fields { fields, names, .. } = &mut self.kind
            && names.insert((namespace, local))
        {
            fields.push(XmpProperty::new(namespace, local, value));
        }
    }

    /// The structure or array, read whole; `None` for a structure with two
    /// `rdf:value`s.
    fn finish(self) -> Option<Finished> {
        let mut qualifiers = self.qualifiers;
        Some(match self.kind {
            FrameKind::Fields { values: true, .. } => return None,
            FrameKind::Fields {
                fields,
                value: Some(mut value),
                ..
            } => {
                // The fields qualify the value, after the qualifiers found
                // before them; a name already there is left out. The
                // fields' names are already unique, so each is checked
                // against those few alone.
                let before = qualifiers.len();
                for field in fields {
                    let known = qualifiers[..before].iter().any(|qualifier| {
                        qualifier.namespace == field.namespace && qualifier.name == field.name
                    });
                    if !known {
                        qualifiers.push(field);
                    }
                }
                value.qualifiers = qualifiers;
                Finished::Qualified(value)
            }
            FrameKind::Fields { fields, .. } => Finished::New(XmpValue {
                form: XmpForm::Structure(fields),
                qualifiers,
            }),
            FrameKind::Items { kind, items } => Finished::New(XmpValue {
                form: XmpForm::Array { kind, items },
                qualifiers,
            }),
        })
    }
}

/// The value of an attribute that stands for a property, a field or a
/// qualifier: a simple value, but a URI for `rdf:type`, whose value RDF
/// reads as a URI reference, as a typed node's type is.
fn attribute_value(attribute: Attribute<'_>) -> XmpValue {
    match (attribute.namespace, attribute.local) {
        (Some(RDF), "type") => XmpValue::uri(attribute.value),
        _ => XmpValue::simple(attribute.value),
    }
}

/// Whether a top-level `rdf:Description` holds a property set XMP Part 1
/// allows (§7.4): no text but white space, no `xml:lang`, and no RDF
/// attribute but `rdf:about` and `rdf:type`.
fn is_property_set(description: Element<'_>) -> bool {
    let text = description.children().any(|child| match child {
        Child::Text(run) => !xml::is_blank(run),
        Child::Element(_) => false,
    });
    !text
        && description
            .attributes()
            .all(|attribute| match (attribute.namespace, attribute.local) {
                (Some(RDF), local) => local == "about" || local == "type",
                (Some(XML), local) => local != "lang",
                _ => true,
            })
}

/// The namespace of a property element, if XMP allows its name for a
/// property (XMP Part 1, §6.2). Of the RDF namespace, only `rdf:type` is
/// allowed; nothing of the XML namespace, and nothing without one.
fn property_namespace(element: Element<'_>) -> Option<&str> {
    match (element.namespace(), element.local()) {
        (Some(RDF), local) if local != "type" => None,
        (Some(XML) | None, _) => None,
        (namespace, _) => namespace,
    }
}

#[cfg(test)]
mod tests;
