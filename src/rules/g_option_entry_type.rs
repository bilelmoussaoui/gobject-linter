use std::{borrow::Cow, collections::HashMap};

use gobject_ast::model::{
    Designator, Expression, FieldAccessOp, FileModel, FunctionDefItem, InitializerListExpression,
    Parameter, StructField, TopLevelItem, TypeDefItem, TypeInfo, TypedefTarget, UnaryOp,
    VariableDecl,
};

use crate::{
    ast_context::AstContext,
    config::Config,
    rules::{Category, Rule, Violation},
};

pub struct GOptionEntryType;

/// The variable referenced by `arg_data` for each `G_OPTION_ARG_*` value.
/// `Callback` is accepted without checking because its signature is
/// user-defined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExpectedType {
    GBoolean,
    Int,
    Int64,
    Double,
    String,
    StringArray,
    Filename,
    FilenameArray,
    Callback,
}

impl ExpectedType {
    fn from_arg_option(name: &str) -> Option<Self> {
        Some(match name {
            "G_OPTION_ARG_NONE" => Self::GBoolean,
            "G_OPTION_ARG_INT" => Self::Int,
            "G_OPTION_ARG_INT64" => Self::Int64,
            "G_OPTION_ARG_DOUBLE" => Self::Double,
            "G_OPTION_ARG_STRING" => Self::String,
            "G_OPTION_ARG_STRING_ARRAY" => Self::StringArray,
            "G_OPTION_ARG_FILENAME" => Self::Filename,
            "G_OPTION_ARG_FILENAME_ARRAY" => Self::FilenameArray,
            "G_OPTION_ARG_CALLBACK" => Self::Callback,
            _ => return None,
        })
    }

    fn description(self) -> &'static str {
        match self {
            Self::GBoolean => "gboolean",
            Self::Int => "gint",
            Self::Int64 => "gint64",
            Self::Double => "gdouble",
            Self::String | Self::Filename => "gchar *",
            Self::StringArray | Self::FilenameArray => "gchar **",
            Self::Callback => "a GOptionArgFunc callback",
        }
    }

    fn matches(self, ty: &TypeInfo) -> bool {
        match self {
            Self::GBoolean => ty.base_type == "gboolean" && ty.pointer_depth == 0,
            Self::Int => ty.normalized_base_type() == "int" && ty.pointer_depth == 0,
            Self::Int64 => {
                // gint64 is `long long` on 32-bit platforms and `long` on
                // LP64; accept both along with the stdint spelling.
                matches!(ty.normalized_base_type(), "int64_t" | "long" | "long long")
                    && ty.pointer_depth == 0
            }
            Self::Double => ty.normalized_base_type() == "double" && ty.pointer_depth == 0,
            Self::String | Self::Filename => {
                ty.normalized_base_type() == "char" && ty.pointer_depth == 1
            }
            Self::StringArray | Self::FilenameArray => {
                (ty.normalized_base_type() == "char" && ty.pointer_depth == 2)
                    || (ty.base_type == "GStrv" && ty.pointer_depth == 0)
            }
            Self::Callback => true,
        }
    }
}

impl Rule for GOptionEntryType {
    fn name(&self) -> &'static str {
        "g_option_entry_type"
    }

    fn description(&self) -> &'static str {
        "Check that GOptionEntry arg_data variables have the type expected by G_OPTION_ARG_*"
    }

    fn long_description(&self) -> Option<&'static str> {
        Some(include_str!("../../docs/rules/g_option_entry_type.md"))
    }

    fn category(&self) -> Category {
        Category::Correctness
    }

    fn check_all(
        &self,
        ast_context: &AstContext,
        _config: &Config,
        violations: &mut Vec<Violation>,
    ) {
        for (_, file) in ast_context.iter_all_files() {
            let structs = StructIndex::new(file);
            let file_scope: Vec<NameEntry> = file
                .iter_all_items()
                .filter_map(|item| match item {
                    TopLevelItem::Declaration(decl) => Some(NameEntry::from_decl(decl.as_ref())),
                    _ => None,
                })
                .collect();

            for item in file.iter_all_items() {
                match item {
                    TopLevelItem::Declaration(decl) => {
                        self.check_declaration(
                            decl.as_ref(),
                            &file_scope,
                            &structs,
                            file,
                            violations,
                        );
                    }
                    TopLevelItem::FunctionDefinition(func) => {
                        let scope = function_scope(func, &file_scope);
                        for decl in func.iter_local_declarations() {
                            self.check_declaration(decl, &scope, &structs, file, violations);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

impl GOptionEntryType {
    fn check_declaration(
        &self,
        decl: &VariableDecl,
        scope: &[NameEntry],
        structs: &StructIndex,
        file: &FileModel,
        violations: &mut Vec<Violation>,
    ) {
        if decl.type_info.base_type != "GOptionEntry" || decl.type_info.pointer_depth > 1 {
            return;
        }
        let Some(Expression::InitializerList(entries)) = &decl.initializer else {
            return;
        };

        for item in &entries.items {
            let Expression::InitializerList(entry) = &*item.value else {
                continue;
            };
            self.check_entry(entry, scope, structs, file, violations);
        }
    }

    fn check_entry(
        &self,
        entry: &InitializerListExpression,
        scope: &[NameEntry],
        structs: &StructIndex,
        file: &FileModel,
        violations: &mut Vec<Violation>,
    ) {
        let Some(arg_expr) = entry_field(entry, 3, "arg") else {
            return;
        };
        let Some(arg_data) = entry_field(entry, 4, "arg_data") else {
            return;
        };

        let Expression::Identifier(arg) = arg_expr else {
            return;
        };
        let Some(expected) = ExpectedType::from_arg_option(&arg.name) else {
            return;
        };
        if expected == ExpectedType::Callback {
            return;
        }

        let Expression::Unary(unary) = arg_data else {
            return;
        };
        if unary.operator != UnaryOp::AddressOf {
            return;
        }

        let Some((path, ty)) = resolve_operand(&unary.operand, scope, structs) else {
            return;
        };
        // Error recovery can still leave the base type empty when a
        // declaration cannot be parsed; do not guess in that case.
        if ty.base_type.is_empty() || expected.matches(&ty) {
            return;
        }

        violations.push(self.violation_at(
            &file.path,
            arg_data.location(),
            format!(
                "GOptionEntry arg_data for {} must point to {}, but '{}' is declared as {}",
                arg.name,
                expected.description(),
                path,
                ty.display_name(),
            ),
        ));
    }
}

/// `GOptionEntry` struct fields in declaration order.
const GOPTION_ENTRY_FIELDS: [&str; 7] = [
    "long_name",
    "short_name",
    "flags",
    "arg",
    "arg_data",
    "description",
    "arg_description",
];

/// Fetch the initializer for the field called `field_name`, which sits at
/// positional index `position` when no designator is used. Positional items
/// following a designator initialize the fields that come after the
/// designated one (C11 6.7.9p17), so the current field index is tracked while
/// scanning. Give up on positional matching once a designator makes the index
/// untrackable; explicit field designators are still honoured.
fn entry_field<'a>(
    entry: &'a InitializerListExpression,
    position: usize,
    field_name: &str,
) -> Option<&'a Expression> {
    let mut field_index = 0;
    let mut trackable = true;
    for item in &entry.items {
        match &item.designator {
            Some(Designator::Field(name)) => {
                if name == field_name {
                    return Some(&item.value);
                }
                match GOPTION_ENTRY_FIELDS.iter().position(|f| *f == name) {
                    Some(pos) => field_index = pos + 1,
                    None => trackable = false,
                }
            }
            Some(Designator::Subscript(_)) => trackable = false,
            None if trackable => {
                if field_index == position {
                    return Some(&item.value);
                }
                field_index += 1;
            }
            None => {}
        }
    }
    None
}

/// A named typed entity an expression can resolve to: a variable declaration
/// or a function parameter.
#[derive(Clone, Copy)]
struct NameEntry<'a> {
    name: &'a str,
    type_info: &'a TypeInfo,
    /// True when the declaration carries an explicit array size (`bool
    /// arr[4]`); subscripting such an array keeps the declared element type.
    is_array: bool,
    start_byte: usize,
}

impl<'a> NameEntry<'a> {
    fn from_decl(decl: &'a VariableDecl) -> Self {
        Self {
            name: decl.name.as_str(),
            type_info: &decl.type_info,
            is_array: decl.array_size.is_some(),
            start_byte: decl.location.start_byte,
        }
    }
}

/// Scope of a function: its parameters, local declarations, and the file
/// declarations. The nearest declaration before the reference wins, which
/// approximates C scoping and shadowing.
fn function_scope<'a>(
    func: &'a FunctionDefItem,
    file_scope: &[NameEntry<'a>],
) -> Vec<NameEntry<'a>> {
    let mut scope = file_scope.to_vec();
    for param in &func.parameters {
        if let Parameter::Regular {
            name: Some(name),
            type_info,
            location,
            ..
        } = param
        {
            scope.push(NameEntry {
                name,
                type_info,
                is_array: false,
                start_byte: location.start_byte,
            });
        }
    }
    scope.extend(func.iter_local_declarations().map(NameEntry::from_decl));
    scope
}

/// Resolve a name in `scope` to the nearest declaration before `reference`.
fn resolve_name<'a>(
    scope: &[NameEntry<'a>],
    name: &str,
    reference: usize,
) -> Option<NameEntry<'a>> {
    scope
        .iter()
        .copied()
        .filter(|entry| entry.name == name && entry.start_byte < reference)
        .max_by_key(|entry| entry.start_byte)
}

/// Struct and typedef field lookup for a single file. Only definitions
/// visible in the same file are indexed; anything else is conservatively
/// skipped.
struct StructIndex<'a> {
    fields: HashMap<&'a str, Vec<&'a StructField>>,
    /// typedef name → underlying type name (`typedef struct _Foo Foo`)
    aliases: HashMap<&'a str, &'a str>,
}

impl<'a> StructIndex<'a> {
    fn new(file: &'a FileModel) -> Self {
        let mut fields: HashMap<&'a str, Vec<&'a StructField>> = HashMap::new();
        let mut aliases = HashMap::new();
        for item in file.iter_all_items() {
            let TopLevelItem::TypeDefinition(td) = item else {
                continue;
            };
            match td {
                TypeDefItem::Typedef {
                    name,
                    target,
                    struct_fields,
                    ..
                } => {
                    if !struct_fields.is_empty() {
                        fields
                            .entry(name.as_str())
                            .or_default()
                            .extend(struct_fields.iter());
                    } else if let TypedefTarget::Type(ti) = target {
                        aliases.insert(name.as_str(), ti.base_type.as_str());
                    }
                }
                TypeDefItem::Struct {
                    name, fields: fs, ..
                } => {
                    fields.entry(name.as_str()).or_default().extend(fs.iter());
                }
                TypeDefItem::Enum(_) => {}
            }
        }
        Self { fields, aliases }
    }

    /// Type of `field` in the struct named `struct_name`, chasing typedef
    /// aliases on the way (`Foo` → `_Foo`).
    fn field_type(&self, struct_name: &str, field: &str) -> Option<&'a TypeInfo> {
        let mut name = struct_name;
        for _ in 0..4 {
            if let Some(fields) = self.fields.get(name) {
                return fields
                    .iter()
                    .find(|f| f.field_name.as_deref() == Some(field))
                    .map(|f| &f.field_type);
            }
            name = self.aliases.get(name).copied()?;
        }
        None
    }
}

/// Resolve the type an `arg_data` operand refers to, along with a source-like
/// path (`ctx->bad_none`, `arr_str[2]`) used in violation messages. Returns
/// `None` when the type cannot be determined; the caller then skips the
/// entry rather than guessing.
fn resolve_operand<'a>(
    expr: &Expression,
    scope: &[NameEntry<'a>],
    structs: &StructIndex<'a>,
) -> Option<(String, Cow<'a, TypeInfo>)> {
    match expr {
        Expression::Identifier(id) => {
            let entry = resolve_name(scope, &id.name, id.location.start_byte)?;
            Some((id.name.clone(), Cow::Borrowed(entry.type_info)))
        }
        Expression::FieldAccess(access) => {
            let (base_path, base_ty) = resolve_operand(&access.base, scope, structs)?;
            let (op, deref) = match access.operator {
                FieldAccessOp::Arrow => ("->", 1),
                FieldAccessOp::Dot => (".", 0),
            };
            if base_ty.pointer_depth != deref {
                return None;
            }
            let field_ty = structs.field_type(&base_ty.base_type, &access.field)?;
            Some((
                format!("{base_path}{op}{}", access.field),
                Cow::Borrowed(field_ty),
            ))
        }
        Expression::Subscript(sub) => {
            // Subscripting a sized array keeps the element type (including
            // arrays of pointers, `char *names[4]`); subscripting a pointer
            // removes one indirection level.
            let (path, ty) = match &*sub.array {
                Expression::Identifier(id) => {
                    let entry = resolve_name(scope, &id.name, id.location.start_byte)?;
                    if entry.is_array {
                        (id.name.clone(), Cow::Borrowed(entry.type_info))
                    } else {
                        let mut elem = entry.type_info.clone();
                        if elem.pointer_depth == 0 {
                            return None;
                        }
                        elem.pointer_depth -= 1;
                        (id.name.clone(), Cow::Owned(elem))
                    }
                }
                array => {
                    let (path, ty) = resolve_operand(array, scope, structs)?;
                    let mut elem = ty.into_owned();
                    elem.pointer_depth = elem.pointer_depth.saturating_sub(1);
                    (path, Cow::Owned(elem))
                }
            };
            let index = render_index(&sub.index);
            Some((format!("{path}[{index}]"), ty))
        }
        _ => None,
    }
}

/// Render a subscript index for violation messages; empty when it is not a
/// simple literal or identifier.
fn render_index(expr: &Expression) -> String {
    match expr {
        Expression::NumberLiteral(n) => n.value.clone(),
        Expression::Identifier(id) => id.name.clone(),
        _ => String::new(),
    }
}
