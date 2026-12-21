use crate::components::{DidLabel, ParticipantContextStateLabel};
use crate::models::ParticipantItem;
use patternfly_yew::prelude::*;
use yew::prelude::*;

#[derive(Clone, Debug, PartialEq, Properties)]
pub struct ShowParticipantProps {
  pub participant: ParticipantItem,
}

#[component]
pub fn ShowParticipant(props: &ShowParticipantProps) -> Html {
  html!(
    <DescriptionList mode={[DescriptionListMode::Horizontal]}>
      <DescriptionGroup term="Id">{ &props.participant.id }</DescriptionGroup>
      <DescriptionGroup term="Identity">{ &props.participant.identity }</DescriptionGroup>
      <DescriptionGroup term="DID">
        <DidLabel did={props.participant.identity.clone()} />
      </DescriptionGroup>
      <DescriptionGroup term="State">
        <ParticipantContextStateLabel participant_context_state={props.participant.state.clone()} />
      </DescriptionGroup>
    </DescriptionList>
  )
}
