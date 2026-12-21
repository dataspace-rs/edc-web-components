use crate::components::ShowParticipant;
use crate::contexts::use_edc_connector_context;
use crate::models::ParticipantItem;
use edc_connector_client::types::participants::{ParticipantContext, ParticipantContextState};
use patternfly_yew::prelude::*;
use yew::platform::spawn_local;
use yew::prelude::*;
use yew::suspense::use_future_with;

#[derive(Clone, Debug, PartialEq, Properties)]
pub struct ShowParticipantPageProps {
  #[prop_or("Participant".to_string())]
  pub title: String,
  #[prop_or(None)]
  pub tag_line: Option<String>,
  pub participant_id: String,
}

#[component]
pub fn ShowParticipantPage(props: &ShowParticipantPageProps) -> Html {
  let tag_line = props
    .tag_line
    .as_ref()
    .map(|tag_line| html!(<p>{ tag_line }</p>))
    .unwrap_or_default();

  html!(
    <>
      <Title level={Level::H2} size={Size::XXXLarge}>{ &props.title }</Title>
      { tag_line }
      <Suspense fallback={html! {<Bullseye><Spinner /></Bullseye>}}>
        <ShowParticipantPageInner participant_id={props.participant_id.clone()} />
      </Suspense>
    </>
  )
}

#[component]
pub fn ShowParticipantPageInner(props: &ShowParticipantPageProps) -> HtmlResult {
  let edc_connector_client = use_edc_connector_context();

  let participant = use_future_with(
    (props.participant_id.clone(), edc_connector_client.clone()),
    |properties| async move {
      let (participant_id, edc_connector_client) = (*properties).clone();

      if let Some(client) = edc_connector_client.get_client() {
        client
          .participants(edc_connector_client::EdcConnectorApiVersion::V5Beta)
          .get(&participant_id)
          .await
          .ok()
          .map(ParticipantItem::from)
      } else {
        None
      }
    },
  )?;

  let participant = (*participant).clone();

  let on_update = use_callback(
    (props.participant_id.clone(), edc_connector_client.clone()),
    |participant_item: ParticipantItem, (participant_id, edc_connector_client)| {
      let edc_connector_client = edc_connector_client.clone();
      let participant_id = participant_id.clone();
      let participant_item = participant_item.clone();

      spawn_local(async move {
        if let Some(client) = edc_connector_client.get_client() {
          let participant_context = ParticipantContext::builder()
            .id(participant_id.clone())
            .identity(participant_item.identity)
            .state(participant_item.state)
            .build();

          client
            .participants(edc_connector_client::EdcConnectorApiVersion::V5Beta)
            .update(&participant_context)
            .await
            .ok();
        };
      });
    },
  );

  if let Some(participant) = participant {
    let on_update = {
      let participant = participant.clone();

      on_update.reform(move |state| {
        let mut participant = participant.clone();
        participant.state = state;
        participant
      })
    };

    let actions = match &participant.state {
      ParticipantContextState::Created | ParticipantContextState::Deactivated => {
        html!(
          <Button
            variant={ButtonVariant::Primary}
            onclick={on_update.reform(move |_| ParticipantContextState::Activated)}
          >
            { "Activate" }
          </Button>
        )
      }
      ParticipantContextState::Activated => {
        html!(
          <Button
            variant={ButtonVariant::Danger}
            onclick={on_update.reform(|_| ParticipantContextState::Deactivated)}
          >
            { "Deactivate" }
          </Button>
        )
      }
      _ => html! {},
    };

    Ok(html!(
      <>
        <ShowParticipant participant={participant.clone()} />
        { actions }
      </>
    ))
  } else {
    Ok(html!(
      format!(
      "Participant with id {} not found.",
      props.participant_id
    )
    ))
  }
}
