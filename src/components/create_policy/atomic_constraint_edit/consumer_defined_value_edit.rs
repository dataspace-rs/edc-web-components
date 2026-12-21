use super::value_descriptor::{LeafType, RangeInput, ValueDescriptorInput};
use crate::components::StringListEdit;
use patternfly_yew::prelude::*;
use serde_json::Value;
use yew::prelude::*;

#[derive(Clone, PartialEq, Properties)]
pub struct ConsumerDefinedValueEditProps {
  /// The descriptor when the editor opens; later changes come from the editor itself.
  pub value: Value,
  /// Emits the descriptor each time the form holds a well-formed one.
  pub onchange: Callback<Value>,
}

fn checkbox_state(checked: bool) -> CheckboxState {
  if checked {
    CheckboxState::Checked
  } else {
    CheckboxState::Unchecked
  }
}

fn is_checked(state: CheckboxState) -> bool {
  state == CheckboxState::Checked
}

/// Edits a consumer-defined value descriptor: the consumer chooses the right operand
/// when negotiating, within the type, allowed values and validators set here.
#[component]
pub fn ConsumerDefinedValueEdit(props: &ConsumerDefinedValueEditProps) -> Html {
  let input = use_state(|| ValueDescriptorInput::from_value(&props.value).unwrap_or_default());

  let errors = match input.to_value() {
    Ok(_) => vec![],
    Err(errors) => errors,
  };

  // Every change goes through here: keep the input, emit the descriptor when well-formed.
  let update = use_callback(
    (input.setter(), props.onchange.clone()),
    |updated: ValueDescriptorInput, (input_setter, onchange)| {
      if let Ok(value) = updated.to_value() {
        onchange.emit(value);
      }
      input_setter.set(updated);
    },
  );

  let modify = |change: fn(&mut ValueDescriptorInput, String)| {
    let input = (*input).clone();
    update.reform(move |value: String| {
      let mut input = input.clone();
      change(&mut input, value);
      input
    })
  };

  let modify_flag = |change: fn(&mut ValueDescriptorInput, bool)| {
    let input = (*input).clone();
    update.reform(move |state: CheckboxState| {
      let mut input = input.clone();
      change(&mut input, is_checked(state));
      input
    })
  };

  let modify_list = |change: fn(&mut ValueDescriptorInput, Vec<String>)| {
    let input = (*input).clone();
    update.reform(move |values: Vec<String>| {
      let mut input = input.clone();
      change(&mut input, values);
      input
    })
  };

  let onchange_leaf_type = {
    let input = (*input).clone();
    update.reform(move |leaf_type: Option<LeafType>| ValueDescriptorInput {
      leaf_type: leaf_type.unwrap_or_default(),
      ..input.clone()
    })
  };

  let leaf_type_options = LeafType::ALL.into_iter().map(|leaf_type| {
    html_nested!(
      <FormSelectOption<LeafType>
        value={leaf_type}
        description={leaf_type.label()}
        selected={leaf_type == input.leaf_type}
      />
    )
  });

  let placeholder = input.leaf_type.placeholder();

  let default_value = if input.is_array {
    html!(
      <StringListEdit
        values={input.default_values.clone()}
        onchange={modify_list(|input, values| input.default_values = values)}
        add_button_label="Add default value"
      />
    )
  } else {
    html!(
      <TextInput
        value={input.default_value.clone()}
        {placeholder}
        onchange={modify(|input, value| input.default_value = value)}
      />
    )
  };

  let pattern = (input.leaf_type == LeafType::String).then(|| {
    html!(
      <FormGroup label="Pattern (regular expression)">
        <TextInput
          value={input.pattern.clone()}
          placeholder="^[A-Z]{3}-[0-9]{4,8}$"
          onchange={modify(|input, value| input.pattern = value)}
        />
      </FormGroup>
    )
  });

  let ranges = input.leaf_type.is_numeric().then(|| {
    let modify_range = |index: usize, change: fn(&mut RangeInput, String)| {
      let input = (*input).clone();
      update.reform(move |value: String| {
        let mut input = input.clone();
        change(&mut input.ranges[index], value);
        input
      })
    };

    let modify_range_flag = |index: usize, change: fn(&mut RangeInput, bool)| {
      let input = (*input).clone();
      update.reform(move |state: CheckboxState| {
        let mut input = input.clone();
        change(&mut input.ranges[index], is_checked(state));
        input
      })
    };

    let rows = input.ranges.iter().enumerate().map(|(index, range)| {
      let delete = {
        let input = (*input).clone();
        update.reform(move |_| {
          let mut input = input.clone();
          input.ranges.remove(index);
          input
        })
      };

      html_nested!(
        <StackItem>
          <Split gutter=true>
            <SplitItem fill=true>
              <TextInput
                value={range.minimum.clone()}
                placeholder="Minimum"
                onchange={modify_range(index, |range, value| range.minimum = value)}
              />
            </SplitItem>
            <SplitItem>
              <Checkbox
                label={html!("inclusive")}
                checked={checkbox_state(range.minimum_inclusive)}
                onchange={modify_range_flag(index, |range, value| range.minimum_inclusive = value)}
              />
            </SplitItem>
            <SplitItem fill=true>
              <TextInput
                value={range.maximum.clone()}
                placeholder="Maximum"
                onchange={modify_range(index, |range, value| range.maximum = value)}
              />
            </SplitItem>
            <SplitItem>
              <Checkbox
                label={html!("inclusive")}
                checked={checkbox_state(range.maximum_inclusive)}
                onchange={modify_range_flag(index, |range, value| range.maximum_inclusive = value)}
              />
            </SplitItem>
            <SplitItem>
              <Button variant={ButtonVariant::Danger} icon={Icon::Trash} onclick={delete} />
            </SplitItem>
          </Split>
        </StackItem>
      )
    });

    let add_range = {
      let input = (*input).clone();
      update.reform(move |_| {
        let mut input = input.clone();
        input.ranges.push(RangeInput::default());
        input
      })
    };

    html!(
      <FormGroup label="Ranges (the value must be in one of them)">
        <Stack gutter=true>
          { for rows }
          <StackItem>
            <Button variant={ButtonVariant::Secondary} onclick={add_range}>{ "Add range" }</Button>
          </StackItem>
        </Stack>
      </FormGroup>
    )
  });

  let errors = (!errors.is_empty()).then(|| {
    let items = errors.into_iter().map(|error| {
      html_nested!(
        <HelperTextItem variant={HelperTextItemVariant::Error}>{ error }</HelperTextItem>
      )
    });

    html!(<HelperText>{ for items }</HelperText>)
  });

  html!(
    <Stack gutter=true>
      <StackItem>
        <Split gutter=true>
          <SplitItem fill=true>
            <FormGroup label="Value type" required=true>
              <FormSelect<LeafType>
                value={Some(input.leaf_type)}
                required=true
                onchange={onchange_leaf_type}
              >
                { for leaf_type_options }
              </FormSelect<LeafType>>
            </FormGroup>
          </SplitItem>
          <SplitItem>
            <Checkbox
              label={html!("List of values")}
              checked={checkbox_state(input.is_array)}
              onchange={modify_flag(|input, value| input.is_array = value)}
            />
          </SplitItem>
          <SplitItem>
            <Checkbox
              label={html!("Required")}
              checked={checkbox_state(input.required)}
              onchange={modify_flag(|input, value| input.required = value)}
            />
          </SplitItem>
        </Split>
      </StackItem>
      <StackItem>
        <FormGroup label="Default value">{ default_value }</FormGroup>
      </StackItem>
      <StackItem>
        <FormGroup label="Allowed values (any value when empty)">
          <StringListEdit
            values={input.allowed_values.clone()}
            onchange={modify_list(|input, values| input.allowed_values = values)}
            add_button_label="Add allowed value"
          />
        </FormGroup>
      </StackItem>
      { for pattern.map(|pattern| html!(<StackItem>{ pattern }</StackItem>)) }
      { for ranges.map(|ranges| html!(<StackItem>{ ranges }</StackItem>)) }
      { for errors.map(|errors| html!(<StackItem>{ errors }</StackItem>)) }
    </Stack>
  )
}
