//! Consumer-defined constraint values, as specified by
//! "ODRL Policies: Consumer-Defined Constraint Values 1.0"
//! (<https://pages.rd.cst.fr/tamis-in-tems/specifications/policy-consumer-defined/>).
//!
//! The right operand of a constraint is a value descriptor instead of a literal: the
//! consumer chooses the value when negotiating the contract.

use serde_json::{Map, Value, json};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

pub const TAMIS_POLICY_NAMESPACE: &str = "http://tamis.media/ontologies/tamis-policy/2026#";

/// The JSON-LD context of the specification (section 8.2), embedded in each descriptor so
/// its terms expand to the TAMIS policy vocabulary whatever the context of the policy.
fn tamis_policy_context() -> Value {
  json!({
    "@version": 1.1,
    "tamis-policy": TAMIS_POLICY_NAMESPACE,
    "ValueDescriptor": "tamis-policy:ValueDescriptor",
    "Validator": "tamis-policy:Validator",
    "Range": "tamis-policy:Range",
    "valueType": "tamis-policy:valueType",
    "consumerDefined": "tamis-policy:consumerDefined",
    "required": "tamis-policy:required",
    "pattern": "tamis-policy:pattern",
    "minimumInclusive": "tamis-policy:minimumInclusive",
    "maximumInclusive": "tamis-policy:maximumInclusive",
    "defaultValue": { "@id": "tamis-policy:defaultValue", "@type": "@json" },
    "allowedValues": { "@id": "tamis-policy:allowedValues", "@type": "@json" },
    "consumerValue": { "@id": "tamis-policy:consumerValue", "@type": "@json" },
    "minimum": { "@id": "tamis-policy:minimum", "@type": "@json" },
    "maximum": { "@id": "tamis-policy:maximum", "@type": "@json" },
    "validators": { "@id": "tamis-policy:validators", "@container": "@set" },
    "ranges": { "@id": "tamis-policy:ranges", "@container": "@set" }
  })
}

/// A value type that is not an array.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LeafType {
  #[default]
  String,
  Integer,
  UnsignedInteger,
  Boolean,
  Decimal,
  RationalInteger,
  RationalUnsignedInteger,
}

impl LeafType {
  pub const ALL: [LeafType; 7] = [
    LeafType::String,
    LeafType::Integer,
    LeafType::UnsignedInteger,
    LeafType::Boolean,
    LeafType::Decimal,
    LeafType::RationalInteger,
    LeafType::RationalUnsignedInteger,
  ];

  pub fn as_str(&self) -> &'static str {
    match self {
      LeafType::String => "string",
      LeafType::Integer => "integer",
      LeafType::UnsignedInteger => "unsignedInteger",
      LeafType::Boolean => "boolean",
      LeafType::Decimal => "decimal",
      LeafType::RationalInteger => "rational(integer)",
      LeafType::RationalUnsignedInteger => "rational(unsignedInteger)",
    }
  }

  pub fn label(&self) -> &'static str {
    match self {
      LeafType::String => "Text",
      LeafType::Integer => "Integer",
      LeafType::UnsignedInteger => "Unsigned integer",
      LeafType::Boolean => "Boolean",
      LeafType::Decimal => "Decimal",
      LeafType::RationalInteger => "Rational (p/q)",
      LeafType::RationalUnsignedInteger => "Unsigned rational (p/q)",
    }
  }

  pub fn placeholder(&self) -> &'static str {
    match self {
      LeafType::String => "FR",
      LeafType::Integer => "-3",
      LeafType::UnsignedInteger => "25",
      LeafType::Boolean => "true",
      LeafType::Decimal => "12.50",
      LeafType::RationalInteger | LeafType::RationalUnsignedInteger => "30000/1001",
    }
  }

  /// Types the `ranges` validator applies to.
  pub fn is_numeric(&self) -> bool {
    !matches!(self, LeafType::String | LeafType::Boolean)
  }

  /// Parses a value typed by the user into its JSON representation. Decimals and
  /// rationals are kept as strings, so they are compared exactly.
  pub fn parse(&self, text: &str) -> Result<Value, String> {
    let trimmed = text.trim();
    let invalid = || format!("\"{text}\" is not a valid {}", self.as_str());

    match self {
      LeafType::String => Ok(Value::String(text.to_string())),
      LeafType::Integer => trimmed
        .parse::<i64>()
        .map(Value::from)
        .map_err(|_| invalid()),
      LeafType::UnsignedInteger => trimmed
        .parse::<u64>()
        .map(Value::from)
        .map_err(|_| invalid()),
      LeafType::Boolean => match trimmed {
        "true" => Ok(Value::Bool(true)),
        "false" => Ok(Value::Bool(false)),
        _ => Err(invalid()),
      },
      LeafType::Decimal => parse_decimal(trimmed)
        .map(|_| Value::String(trimmed.to_string()))
        .ok_or_else(invalid),
      LeafType::RationalInteger | LeafType::RationalUnsignedInteger => {
        let signed = *self == LeafType::RationalInteger;

        parse_rational(trimmed, signed)
          .map(|_| Value::String(trimmed.to_string()))
          .ok_or_else(invalid)
      }
    }
  }

  /// The exact numeric value of a value of this type, for range checks.
  fn ratio(&self, text: &str) -> Option<Ratio> {
    let text = text.trim();

    match self {
      LeafType::Integer | LeafType::UnsignedInteger => text
        .parse::<i128>()
        .ok()
        .map(|numerator| Ratio(numerator, 1)),
      LeafType::Decimal => parse_decimal(text),
      LeafType::RationalInteger => parse_rational(text, true),
      LeafType::RationalUnsignedInteger => parse_rational(text, false),
      LeafType::String | LeafType::Boolean => None,
    }
  }
}

impl fmt::Display for LeafType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.as_str())
  }
}

impl FromStr for LeafType {
  type Err = ();

  fn from_str(value: &str) -> Result<Self, Self::Err> {
    LeafType::ALL
      .into_iter()
      .find(|leaf_type| leaf_type.as_str() == value)
      .ok_or(())
  }
}

/// An exact number `numerator / denominator`, with a positive denominator.
#[derive(Clone, Copy, Debug)]
struct Ratio(i128, i128);

impl Ratio {
  /// Compares by cross-multiplication; `None` on overflow.
  fn compare(&self, other: &Ratio) -> Option<Ordering> {
    let left = self.0.checked_mul(other.1)?;
    let right = other.0.checked_mul(self.1)?;
    Some(left.cmp(&right))
  }
}

fn is_digits(value: &str) -> bool {
  !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn strip_sign(value: &str) -> (bool, &str) {
  match value.as_bytes().first() {
    Some(b'-') => (true, &value[1..]),
    Some(b'+') => (false, &value[1..]),
    _ => (false, value),
  }
}

/// `[+-]?digits(.digits)?`
fn parse_decimal(value: &str) -> Option<Ratio> {
  let (negative, unsigned) = strip_sign(value);
  let (integer, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));

  if !is_digits(integer) || (unsigned.contains('.') && !is_digits(fraction)) {
    return None;
  }

  let denominator = 10_i128.checked_pow(fraction.len() as u32)?;
  let numerator = format!("{integer}{fraction}").parse::<i128>().ok()?;

  Some(Ratio(
    if negative { -numerator } else { numerator },
    denominator,
  ))
}

/// `p/q` with `q > 0`; `p` may only be signed when `signed`.
fn parse_rational(value: &str, signed: bool) -> Option<Ratio> {
  let (numerator, denominator) = value.split_once('/')?;
  let (negative, numerator_digits) = strip_sign(numerator);

  if (!signed && numerator_digits.len() != numerator.len())
    || !is_digits(numerator_digits)
    || !is_digits(denominator)
  {
    return None;
  }

  let numerator = numerator_digits.parse::<i128>().ok()?;
  let denominator = denominator
    .parse::<i128>()
    .ok()
    .filter(|value| *value > 0)?;

  Some(Ratio(
    if negative { -numerator } else { numerator },
    denominator,
  ))
}

/// A range of the `ranges` validator, as typed by the user. An empty bound is absent.
#[derive(Clone, Debug, PartialEq)]
pub struct RangeInput {
  pub minimum: String,
  pub maximum: String,
  pub minimum_inclusive: bool,
  pub maximum_inclusive: bool,
}

impl Default for RangeInput {
  fn default() -> Self {
    Self {
      minimum: String::new(),
      maximum: String::new(),
      minimum_inclusive: true,
      maximum_inclusive: false,
    }
  }
}

impl RangeInput {
  /// Whether `value` is in the range; `None` when it cannot be decided.
  fn contains(&self, leaf_type: LeafType, value: &Ratio) -> Option<bool> {
    let above_minimum = match self.minimum.trim() {
      "" => true,
      minimum => {
        let ordering = value.compare(&leaf_type.ratio(minimum)?)?;
        ordering == Ordering::Greater || (self.minimum_inclusive && ordering == Ordering::Equal)
      }
    };

    let below_maximum = match self.maximum.trim() {
      "" => true,
      maximum => {
        let ordering = value.compare(&leaf_type.ratio(maximum)?)?;
        ordering == Ordering::Less || (self.maximum_inclusive && ordering == Ordering::Equal)
      }
    };

    Some(above_minimum && below_maximum)
  }
}

/// A consumer-defined value descriptor, as edited in the form: values are kept as typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ValueDescriptorInput {
  pub leaf_type: LeafType,
  /// `array(leaf_type)` instead of `leaf_type`.
  pub is_array: bool,
  pub required: bool,
  /// The default value of a scalar type; empty for none.
  pub default_value: String,
  /// The default value of an array type; empty for none.
  pub default_values: Vec<String>,
  pub allowed_values: Vec<String>,
  /// Only for the string type; empty for none.
  pub pattern: String,
  /// Only for numeric types.
  pub ranges: Vec<RangeInput>,
}

impl ValueDescriptorInput {
  pub fn value_type(&self) -> String {
    if self.is_array {
      format!("array({})", self.leaf_type)
    } else {
      self.leaf_type.to_string()
    }
  }

  fn has_pattern(&self) -> bool {
    self.leaf_type == LeafType::String && !self.pattern.is_empty()
  }

  fn active_ranges(&self) -> &[RangeInput] {
    if self.leaf_type.is_numeric() {
      &self.ranges
    } else {
      &[]
    }
  }

  /// Checks a leaf value against the allowed values and the ranges.
  fn check_leaf(&self, text: &str, allowed_values: &[Value]) -> Result<Value, String> {
    let value = self.leaf_type.parse(text)?;

    if !allowed_values.is_empty() && !allowed_values.contains(&value) {
      return Err(format!("\"{text}\" is not one of the allowed values"));
    }

    let ranges = self.active_ranges();

    if !ranges.is_empty()
      && let Some(ratio) = self.leaf_type.ratio(text)
    {
      let in_some_range = ranges
        .iter()
        .any(|range| range.contains(self.leaf_type, &ratio).unwrap_or(true));

      if !in_some_range {
        return Err(format!("\"{text}\" is outside of the ranges"));
      }
    }

    Ok(value)
  }

  /// Builds the descriptor to put in the right operand, or the reasons it is not
  /// well-formed (section 4.5 of the specification).
  pub fn to_value(&self) -> Result<Value, Vec<String>> {
    let mut errors = vec![];

    let mut allowed_values: Vec<Value> = vec![];
    for (index, text) in self.allowed_values.iter().enumerate() {
      match self.leaf_type.parse(text) {
        Ok(value) if allowed_values.contains(&value) => errors.push(format!(
          "Allowed value #{}: \"{text}\" is duplicated",
          index + 1
        )),
        Ok(value) => allowed_values.push(value),
        Err(error) => errors.push(format!("Allowed value #{}: {error}", index + 1)),
      }
    }

    let mut validators = vec![];

    if self.has_pattern() {
      validators.push(json!({ "pattern": self.pattern }));
    }

    let mut ranges = vec![];
    for (index, range) in self.active_ranges().iter().enumerate() {
      let label = format!("Range #{}", index + 1);
      let mut object = Map::new();

      if range.minimum.trim().is_empty() && range.maximum.trim().is_empty() {
        errors.push(format!("{label}: give a minimum, a maximum or both"));
        continue;
      }

      for (key, bound) in [("minimum", &range.minimum), ("maximum", &range.maximum)] {
        if !bound.trim().is_empty() {
          match self.leaf_type.parse(bound) {
            Ok(value) => {
              object.insert(key.to_string(), value);
            }
            Err(error) => errors.push(format!("{label}: {error}")),
          }
        }
      }

      if let (Some(minimum), Some(maximum)) = (
        self.leaf_type.ratio(&range.minimum),
        self.leaf_type.ratio(&range.maximum),
      ) {
        let is_empty = match minimum.compare(&maximum) {
          Some(Ordering::Greater) => true,
          Some(Ordering::Equal) => !(range.minimum_inclusive && range.maximum_inclusive),
          _ => false,
        };

        if is_empty {
          errors.push(format!("{label}: the range is empty"));
        }
      }

      object.insert(
        "minimumInclusive".to_string(),
        Value::Bool(range.minimum_inclusive),
      );
      object.insert(
        "maximumInclusive".to_string(),
        Value::Bool(range.maximum_inclusive),
      );
      ranges.push(Value::Object(object));
    }

    if !ranges.is_empty() {
      validators.push(json!({ "ranges": ranges }));
    }

    let default_value = if self.is_array {
      let values: Vec<Value> = self
        .default_values
        .iter()
        .filter_map(|text| {
          self
            .check_leaf(text, &allowed_values)
            .map_err(|error| errors.push(format!("Default value: {error}")))
            .ok()
        })
        .collect();

      (!self.default_values.is_empty()).then_some(Value::Array(values))
    } else if self.default_value.is_empty() {
      None
    } else {
      self
        .check_leaf(&self.default_value, &allowed_values)
        .map_err(|error| errors.push(format!("Default value: {error}")))
        .ok()
    };

    if !errors.is_empty() {
      return Err(errors);
    }

    let mut descriptor = Map::new();
    descriptor.insert("@context".to_string(), tamis_policy_context());
    descriptor.insert("@type".to_string(), json!("ValueDescriptor"));
    descriptor.insert("valueType".to_string(), json!(self.value_type()));
    descriptor.insert("consumerDefined".to_string(), json!(true));
    descriptor.insert("required".to_string(), json!(self.required));

    if let Some(default_value) = default_value {
      descriptor.insert("defaultValue".to_string(), default_value);
    }
    if !allowed_values.is_empty() {
      descriptor.insert("allowedValues".to_string(), Value::Array(allowed_values));
    }
    if !validators.is_empty() {
      descriptor.insert("validators".to_string(), Value::Array(validators));
    }

    Ok(Value::Object(descriptor))
  }

  /// Reads a descriptor back, in compact or expanded JSON-LD form. `None` when the value
  /// is not a descriptor this form can edit.
  pub fn from_value(value: &Value) -> Option<Self> {
    let object = value.as_object()?;
    let value_type = get_string(object, "valueType")?;

    let (is_array, leaf_type) = match value_type
      .strip_prefix("array(")
      .and_then(|inner| inner.strip_suffix(')'))
    {
      Some(inner) => (true, inner.parse::<LeafType>().ok()?),
      None => (false, value_type.parse::<LeafType>().ok()?),
    };

    let mut input = ValueDescriptorInput {
      leaf_type,
      is_array,
      required: get_bool(object, "required").unwrap_or(false),
      ..Default::default()
    };

    if let Some(default_value) = get(object, "defaultValue") {
      if is_array {
        input.default_values = as_list(default_value).iter().map(to_text).collect();
      } else {
        input.default_value = to_text(default_value);
      }
    }

    if let Some(allowed_values) = get(object, "allowedValues") {
      input.allowed_values = as_list(allowed_values).iter().map(to_text).collect();
    }

    for validator in get(object, "validators").map(as_list).unwrap_or_default() {
      let Some(validator) = validator.as_object() else {
        continue;
      };

      if let Some(pattern) = get_string(validator, "pattern") {
        input.pattern = pattern;
      }

      for range in get(validator, "ranges").map(as_list).unwrap_or_default() {
        let Some(range) = range.as_object() else {
          continue;
        };

        input.ranges.push(RangeInput {
          minimum: get(range, "minimum").map(to_text).unwrap_or_default(),
          maximum: get(range, "maximum").map(to_text).unwrap_or_default(),
          minimum_inclusive: get_bool(range, "minimumInclusive").unwrap_or(true),
          maximum_inclusive: get_bool(range, "maximumInclusive").unwrap_or(false),
        });
      }
    }

    Some(input)
  }
}

/// Whether a right operand is a value descriptor.
pub fn is_value_descriptor(value: &Value) -> bool {
  value
    .as_object()
    .is_some_and(|object| get(object, "valueType").is_some())
}

/// A member by its term, its `tamis-policy:` compact IRI or its full IRI.
fn get<'a>(object: &'a Map<String, Value>, term: &str) -> Option<&'a Value> {
  object
    .get(term)
    .or_else(|| object.get(&format!("tamis-policy:{term}")))
    .or_else(|| object.get(&format!("{TAMIS_POLICY_NAMESPACE}{term}")))
    .map(unwrap_value)
}

/// Unwraps JSON-LD value objects and one-item arrays.
fn unwrap_value(value: &Value) -> &Value {
  match value {
    Value::Object(object) if object.contains_key("@value") => unwrap_value(&object["@value"]),
    Value::Array(values) if values.len() == 1 && values[0].is_object() => {
      match values[0].as_object() {
        Some(object) if object.contains_key("@value") => unwrap_value(&object["@value"]),
        _ => value,
      }
    }
    _ => value,
  }
}

fn get_string(object: &Map<String, Value>, term: &str) -> Option<String> {
  get(object, term)
    .and_then(Value::as_str)
    .map(str::to_string)
}

fn get_bool(object: &Map<String, Value>, term: &str) -> Option<bool> {
  get(object, term).and_then(Value::as_bool)
}

fn as_list(value: &Value) -> Vec<Value> {
  match value {
    Value::Array(values) => values
      .iter()
      .map(|value| unwrap_value(value).clone())
      .collect(),
    value => vec![value.clone()],
  }
}

fn to_text(value: &Value) -> String {
  match unwrap_value(value) {
    Value::String(value) => value.clone(),
    value => value.to_string(),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn builds_the_count_descriptor_of_the_specification() {
    let input = ValueDescriptorInput {
      leaf_type: LeafType::UnsignedInteger,
      required: true,
      default_value: "10".to_string(),
      ranges: vec![RangeInput {
        minimum: "1".to_string(),
        maximum: "100".to_string(),
        minimum_inclusive: true,
        maximum_inclusive: true,
      }],
      ..Default::default()
    };

    let mut value = input.to_value().unwrap();
    value.as_object_mut().unwrap().remove("@context");

    assert_eq!(
      value,
      json!({
        "@type": "ValueDescriptor",
        "valueType": "unsignedInteger",
        "consumerDefined": true,
        "required": true,
        "defaultValue": 10,
        "validators": [
          { "ranges": [{ "minimum": 1, "maximum": 100, "minimumInclusive": true, "maximumInclusive": true }] }
        ]
      })
    );
  }

  #[test]
  fn builds_an_array_descriptor_with_allowed_values() {
    let input = ValueDescriptorInput {
      is_array: true,
      default_values: vec!["FR".to_string()],
      allowed_values: ["FR", "BE", "CH", "LU"].map(str::to_string).to_vec(),
      ..Default::default()
    };

    let value = input.to_value().unwrap();

    assert_eq!(value["valueType"], json!("array(string)"));
    assert_eq!(value["defaultValue"], json!(["FR"]));
    assert_eq!(value["allowedValues"], json!(["FR", "BE", "CH", "LU"]));
    assert!(value.get("validators").is_none());
  }

  #[test]
  fn rejects_ill_formed_descriptors() {
    let not_allowed = ValueDescriptorInput {
      default_value: "DE".to_string(),
      allowed_values: vec!["FR".to_string(), "FR".to_string()],
      ..Default::default()
    };
    assert_eq!(not_allowed.to_value().unwrap_err().len(), 2);

    let out_of_range = ValueDescriptorInput {
      leaf_type: LeafType::RationalUnsignedInteger,
      default_value: "70/1".to_string(),
      ranges: vec![RangeInput {
        minimum: "24/1".to_string(),
        maximum: "60/1".to_string(),
        ..Default::default()
      }],
      ..Default::default()
    };
    assert!(out_of_range.to_value().is_err());

    let empty_range = ValueDescriptorInput {
      leaf_type: LeafType::Decimal,
      ranges: vec![RangeInput {
        minimum: "1.00".to_string(),
        maximum: "1".to_string(),
        ..Default::default()
      }],
      ..Default::default()
    };
    assert!(empty_range.to_value().is_err());
  }

  #[test]
  fn parses_values_exactly() {
    assert_eq!(LeafType::Decimal.parse("12.50"), Ok(json!("12.50")));
    assert!(LeafType::Decimal.parse("1.").is_err());
    assert_eq!(
      LeafType::RationalUnsignedInteger.parse("30000/1001"),
      Ok(json!("30000/1001"))
    );
    assert!(LeafType::RationalUnsignedInteger.parse("-1/2").is_err());
    assert!(LeafType::RationalInteger.parse("1/0").is_err());
    assert!(LeafType::UnsignedInteger.parse("-1").is_err());
    assert_eq!(LeafType::String.parse(" a "), Ok(json!(" a ")));
  }

  #[test]
  fn reads_back_compact_and_expanded_descriptors() {
    let input = ValueDescriptorInput {
      leaf_type: LeafType::Decimal,
      required: true,
      default_value: "0.50".to_string(),
      ranges: vec![
        RangeInput {
          minimum: "0.00".to_string(),
          maximum: "1.00".to_string(),
          ..Default::default()
        },
        RangeInput {
          minimum: "5.00".to_string(),
          maximum: "10.00".to_string(),
          minimum_inclusive: true,
          maximum_inclusive: true,
        },
      ],
      ..Default::default()
    };

    assert_eq!(
      ValueDescriptorInput::from_value(&input.to_value().unwrap()),
      Some(input)
    );

    let expanded = json!({
      "@type": "tamis-policy:ValueDescriptor",
      "tamis-policy:valueType": "array(integer)",
      "http://tamis.media/ontologies/tamis-policy/2026#required": { "@value": true },
      "tamis-policy:defaultValue": { "@value": [1, 2], "@type": "@json" }
    });

    let read = ValueDescriptorInput::from_value(&expanded).unwrap();
    assert!(read.is_array && read.required);
    assert_eq!(read.leaf_type, LeafType::Integer);
    assert_eq!(read.default_values, vec!["1", "2"]);

    assert!(!is_value_descriptor(&json!("tamis")));
    assert!(
      ValueDescriptorInput::from_value(&json!({ "valueType": "array(array(string))" })).is_none()
    );
  }
}
