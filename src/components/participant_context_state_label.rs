use edc_connector_client::types::participants::ParticipantContextState;
use patternfly_yew::prelude::*;
use yew::prelude::*;

#[derive(Clone, PartialEq, Properties)]
pub struct ParticipantContextStateLabelProps {
  pub participant_context_state: ParticipantContextState,
}

#[component]
pub fn ParticipantContextStateLabel(props: &ParticipantContextStateLabelProps) -> Html {
  let (state, color) = match &props.participant_context_state {
    ParticipantContextState::Created => ("Created".to_string(), Color::Blue),
    ParticipantContextState::Activated => ("Activated".to_string(), Color::Green),
    ParticipantContextState::Deactivated => ("Deactivated".to_string(), Color::Orange),
    ParticipantContextState::Other(state) => (state.to_string(), Color::Grey),
  };

  html!(<Label label={state} color={color} />)
}
