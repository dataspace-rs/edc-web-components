use crate::components::ListParticipants;
use crate::contexts::use_edc_connector_context;
use crate::models::ParticipantItem;
use edc_connector_client::EdcConnectorApiVersion;
use patternfly_yew::prelude::*;
use yew::platform::spawn_local;
use yew::prelude::*;
use yew::suspense::use_future_with;

#[derive(Clone, Debug, PartialEq, Properties)]
pub struct ParticipantPageProps {
  #[prop_or("List Participant".to_string())]
  pub title: String,
  #[prop_or_default]
  pub tag_line: Option<String>,
  #[prop_or("Create a Participant".to_string())]
  pub create_title: String,
  pub on_new_participant: Callback<()>,
  pub onshow: Callback<String>,
}

#[component]
pub fn ParticipantPage(props: &ParticipantPageProps) -> Html {
  let refresh = use_state(|| 0usize);
  let offset = use_state(|| 0usize);
  let limit = use_state(|| 10usize);

  let on_offset = use_callback(
    (refresh.clone(), offset.setter()),
    |offset, (refresh, offset_setter)| {
      offset_setter.set(offset);
      refresh.set(**refresh + 1);
    },
  );

  let on_limit = use_callback(
    (refresh.clone(), limit.setter()),
    |limit, (refresh, limit_setter)| {
      limit_setter.set(limit);
      refresh.set(**refresh + 1);
    },
  );

  let edc_connector_context = use_edc_connector_context();

  let ondelete = use_callback(
    (refresh.clone(), edc_connector_context.clone()),
    |participant_id: String, (refresh, edc_connector_context)| {
      let refresh = refresh.clone();
      let edc_connector_context = edc_connector_context.clone();
      let participant_id = participant_id.clone();

      spawn_local(async move {
        if let Some(client) = edc_connector_context.get_client() {
          let _ = client
            .participants(EdcConnectorApiVersion::V5Beta)
            .delete(&participant_id)
            .await;
          log::warn!("Deleted policy {} - {}", participant_id, *refresh + 1);
          refresh.set(*refresh + 1);
        }
      });
    },
  );

  let tag_line = props
    .tag_line
    .as_ref()
    .map(|tag_line| html!(<p>{ tag_line }</p>))
    .unwrap_or_default();

  html!(
    <Stack gutter=true>
      <StackItem>
        <Split gutter=true>
          <SplitItem fill=true>
            <Title level={Level::H3} size={Size::XXLarge}>{ &props.title }</Title>
            { tag_line }
          </SplitItem>
          <SplitItem>
            <Button
              icon={Icon::Plus}
              onclick={props.on_new_participant.reform(|_| ())}
              variant={ButtonVariant::Primary}
            >
              { &props.create_title }
            </Button>
          </SplitItem>
        </Split>
      </StackItem>
      <StackItem>
        <Suspense>
          <ParticipantPageInner
            offset={*offset}
            limit={*limit}
            {on_offset}
            {on_limit}
            {ondelete}
            onshow={props.onshow.clone()}
            force_refresh={*refresh}
          />
        </Suspense>
      </StackItem>
    </Stack>
  )
}

#[derive(Clone, Debug, PartialEq, Properties)]
pub struct ParticipantPageInnerProps {
  pub offset: usize,
  pub limit: usize,
  pub on_offset: Callback<usize>,
  pub on_limit: Callback<usize>,
  pub ondelete: Callback<String>,
  pub onshow: Callback<String>,
  pub force_refresh: usize,
}

#[component]
pub fn ParticipantPageInner(props: &ParticipantPageInnerProps) -> HtmlResult {
  let edc_connector_context = use_edc_connector_context();

  let participant_items = use_future_with(
    (
      edc_connector_context,
      props.limit,
      props.offset,
      props.force_refresh,
    ),
    |parameters| async move {
      let (edc_connector_context, limit, offset, _) = (*parameters).clone();

      if let Some(client) = edc_connector_context.get_client() {
        client
          .participants(EdcConnectorApiVersion::V5Beta)
          .list(offset as u32, limit as u32)
          .await
          .unwrap_or_default()
          .into_iter()
          .map(ParticipantItem::from)
          .collect::<Vec<_>>()
      } else {
        vec![]
      }
    },
  )?;

  let participant_items = (*participant_items).clone();

  Ok(html!(
    <ListParticipants
      participant_items={participant_items}
      offset={props.offset}
      limit={props.limit}
      onoffset={props.on_offset.clone()}
      onlimit={props.on_limit.clone()}
      ondelete={props.ondelete.clone()}
      onshow={props.onshow.clone()}
    />
  ))
}
