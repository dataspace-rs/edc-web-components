use crate::components::CreateParticipant;
use patternfly_yew::prelude::*;
use yew::prelude::*;

#[derive(Clone, Debug, PartialEq, Properties)]
pub struct NewParticipantPageProps {
  #[prop_or("New Participant".to_string())]
  pub title: String,
  #[prop_or_default]
  pub tag_line: Option<String>,
  pub on_create: Callback<()>,
}

#[component]
pub fn NewParticipantPage(props: &NewParticipantPageProps) -> Html {
  let tag_line = props
    .tag_line
    .as_ref()
    .map(|tag_line| html!(<p>{ tag_line }</p>))
    .unwrap_or_default();

  html!(
    <>
      <Title level={Level::H2} size={Size::XXXLarge}>{ &props.title }</Title>
      { tag_line }
      <CreateParticipant on_create={props.on_create.clone()} />
    </>
  )
}
