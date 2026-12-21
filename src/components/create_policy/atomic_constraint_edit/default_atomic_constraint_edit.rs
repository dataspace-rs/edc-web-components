use super::consumer_defined_value_edit::ConsumerDefinedValueEdit;
use super::value_descriptor::{ValueDescriptorInput, is_value_descriptor};
use crate::components::OperatorSelector;
use crate::components::simple_or_id_field::SimpleOrIdField;
use edc_connector_client::types::policy::{LeftOperand, Operator};
use patternfly_yew::prelude::InputState;
use patternfly_yew::prelude::*;
use serde_json::Value;
use yew::prelude::*;

#[derive(Clone, PartialEq, Properties)]
pub struct DefaultAtomicConstraintEditProps {
  pub index: usize,
  pub left_operand: LeftOperand,
  pub operator: Operator,
  pub right_operand: Value,
  pub onchange: Callback<(usize, LeftOperand, Operator, Value)>,
}

#[component]
pub fn DefaultAtomicConstraintEdit(props: &DefaultAtomicConstraintEditProps) -> Html {
  let left_operand = use_state(|| props.left_operand.clone());
  let operator = use_state(|| props.operator.clone());
  let right_operand = use_state(|| props.right_operand.clone());
  let right_operand_mode = use_state(|| RightOperandMode::of(&props.right_operand));
  let right_operand_json = use_state(|| props.right_operand.to_string());
  let is_right_operand_json_valid = use_state(|| true);

  let onchange_left_operand = {
    let left_operand = left_operand.clone();

    use_callback(
      (
        operator.clone(),
        right_operand.clone(),
        props.index,
        props.onchange.clone(),
      ),
      move |(is_simple, value): (bool, String), (operator, right_operand, index, onchange)| {
        let value = if is_simple {
          LeftOperand::simple(&value)
        } else {
          LeftOperand::id(&value)
        };

        left_operand.set(value.clone());
        onchange.emit((
          *index,
          value,
          (**operator).clone(),
          (**right_operand).clone(),
        ));
      },
    )
  };

  let onchange_operator = use_callback(
    (
      left_operand.clone(),
      right_operand.clone(),
      props.index,
      props.onchange.clone(),
      operator.setter(),
    ),
    move |operator: Operator, (left_operand, right_operand, index, onchange, operator_setter)| {
      operator_setter.set(operator.clone());

      onchange.emit((
        *index,
        (**left_operand).clone(),
        operator,
        (**right_operand).clone(),
      ));
    },
  );

  let emit_right_operand = use_callback(
    (
      left_operand.clone(),
      operator.clone(),
      right_operand.setter(),
      props.index,
      props.onchange.clone(),
    ),
    move |value: Value, (left_operand, operator, right_operand_setter, index, onchange)| {
      right_operand_setter.set(value.clone());
      onchange.emit((
        *index,
        (**left_operand).clone(),
        (**operator).clone(),
        value,
      ));
    },
  );

  // A plain text value: what is typed is the value, without JSON quoting.
  let onchange_text = emit_right_operand.reform(Value::String);

  let onchange_json = {
    let right_operand_json = right_operand_json.clone();
    let is_right_operand_json_valid = is_right_operand_json_valid.clone();
    let emit_right_operand = emit_right_operand.clone();

    Callback::from(move |text: String| {
      let parsed = serde_json::from_str::<Value>(&text);
      is_right_operand_json_valid.set(parsed.is_ok());
      right_operand_json.set(text);

      if let Ok(value) = parsed {
        emit_right_operand.emit(value);
      }
    })
  };

  let onchange_mode = {
    let right_operand = right_operand.clone();
    let right_operand_mode = right_operand_mode.clone();
    let right_operand_json = right_operand_json.clone();
    let is_right_operand_json_valid = is_right_operand_json_valid.clone();
    let emit_right_operand = emit_right_operand.clone();

    Callback::from(move |mode: RightOperandMode| {
      let current = (*right_operand).clone();

      // Carry the current value over to the new mode as well as it fits.
      let value = match mode {
        RightOperandMode::Text => Value::String(text_of(&current)),
        RightOperandMode::Json => {
          right_operand_json.set(current.to_string());
          is_right_operand_json_valid.set(true);
          current
        }
        RightOperandMode::ConsumerDefined => {
          let input = ValueDescriptorInput {
            default_value: text_of(&current),
            ..Default::default()
          };

          input.to_value().unwrap_or(current)
        }
      };

      right_operand_mode.set(mode);
      emit_right_operand.emit(value);
    })
  };

  let (left_operand_is_simple, left_operand_value) = match (*left_operand).clone() {
    LeftOperand::Simple(value) => (true, value),
    LeftOperand::Id { id } => (false, id),
  };

  let mode_selector = {
    let modes = RightOperandMode::ALL.into_iter().map(|mode| {
      html_nested!(
        <MenuAction
          selected={mode == *right_operand_mode}
          onclick={onchange_mode.reform(move |_| mode)}
        >
          { mode.label() }
        </MenuAction>
      )
    });

    html!(<Dropdown text={right_operand_mode.label()}>{ for modes }</Dropdown>)
  };

  let right_operand_input = match *right_operand_mode {
    RightOperandMode::Text => html!(
      <TextInput value={text_of(&right_operand)} placeholder="Value" onchange={onchange_text} />
    ),
    RightOperandMode::Json => {
      let state = if *is_right_operand_json_valid {
        InputState::Success
      } else {
        InputState::Error
      };

      html!(
        <TextInput
          value={(*right_operand_json).clone()}
          placeholder="JSON value, e.g. [\"FR\", \"BE\"]"
          onchange={onchange_json}
          {state}
        />
      )
    }
    RightOperandMode::ConsumerDefined => html!(
      <HelperText>
        <HelperTextItem>
          { "Chosen by the consumer during the contract negotiation" }
        </HelperTextItem>
      </HelperText>
    ),
  };

  let consumer_defined_edit =
    (*right_operand_mode == RightOperandMode::ConsumerDefined).then(|| {
      html!(
        <StackItem>
          <ConsumerDefinedValueEdit
            value={(*right_operand).clone()}
            onchange={emit_right_operand.clone()}
          />
        </StackItem>
      )
    });

  html!(
    <Stack gutter=true>
      <StackItem>
        <Flex>
          <FlexItem modifiers={[FlexModifier::Flex1]}>
            <SimpleOrIdField
              onchange={onchange_left_operand}
              is_simple={left_operand_is_simple}
              value={left_operand_value}
            />
          </FlexItem>
          <FlexItem modifiers={[FlexModifier::Flex1]}>
            <OperatorSelector operator={(*operator).clone()} onchange={onchange_operator} />
          </FlexItem>
          <FlexItem modifiers={[FlexModifier::Flex1]}>
            <Split>
              <SplitItem>{ mode_selector }</SplitItem>
              <SplitItem fill=true>{ right_operand_input }</SplitItem>
            </Split>
          </FlexItem>
        </Flex>
      </StackItem>
      { for consumer_defined_edit }
    </Stack>
  )
}

/// How the right operand is edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RightOperandMode {
  /// A plain string.
  Text,
  /// Any JSON value: numbers, booleans, arrays...
  Json,
  /// A value descriptor: the consumer chooses the value when negotiating.
  ConsumerDefined,
}

impl RightOperandMode {
  const ALL: [RightOperandMode; 3] = [
    RightOperandMode::Text,
    RightOperandMode::Json,
    RightOperandMode::ConsumerDefined,
  ];

  fn of(value: &Value) -> Self {
    if is_value_descriptor(value) && ValueDescriptorInput::from_value(value).is_some() {
      RightOperandMode::ConsumerDefined
    } else if value.is_string() {
      RightOperandMode::Text
    } else {
      RightOperandMode::Json
    }
  }

  fn label(&self) -> &'static str {
    match self {
      RightOperandMode::Text => "Text",
      RightOperandMode::Json => "JSON",
      RightOperandMode::ConsumerDefined => "Consumer defined",
    }
  }
}

/// A value as plain text: a descriptor gives its default value.
fn text_of(value: &Value) -> String {
  match value {
    Value::String(value) => value.clone(),
    Value::Null => String::new(),
    value if is_value_descriptor(value) => ValueDescriptorInput::from_value(value)
      .filter(|input| !input.is_array)
      .map(|input| input.default_value)
      .unwrap_or_default(),
    value => value.to_string(),
  }
}
