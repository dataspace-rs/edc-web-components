use crate::contexts::use_edc_connector_context;
use edc_connector_client::types::participants::NewParticipantContext;
use edc_connector_client::{EdcConnectorApiVersion, Error, ManagementApiErrorDetailKind};
use patternfly_yew::prelude::*;
use yew::platform::spawn_local;
use yew::prelude::*;

#[derive(Clone, Debug, PartialEq, Properties)]
pub struct CreateParticipantProps {
  #[prop_or_default]
  pub on_create: Callback<()>,
}

#[component]
pub fn CreateParticipant(props: &CreateParticipantProps) -> Html {
  let edc_connector_context = use_edc_connector_context();

  let id = use_state(String::new);
  let identity = use_state(String::default);

  let creation_errors = use_state(|| None);

  let onsubmit = use_callback(
    (
      edc_connector_context,
      id.clone(),
      identity.clone(),
      props.on_create.clone(),
      creation_errors.setter(),
    ),
    |event: SubmitEvent,
     (edc_connector_context, id, identity, on_create, creation_errors_setter)| {
      event.prevent_default();

      let edc_connector_context = edc_connector_context.clone();
      let id = (**id).clone();
      let identity = (**identity).clone();

      creation_errors_setter.set(None);

      let on_create = on_create.clone();
      let creation_errors_setter = creation_errors_setter.clone();

      spawn_local(async move {
        let new_participant_context = NewParticipantContext::builder()
          .id(id)
          .identity(identity)
          .build();

        if let Some(client) = edc_connector_context.get_client() {
          if let Err(error) = client
            .participants(EdcConnectorApiVersion::V5Beta)
            .create(&new_participant_context)
            .await
          {
            match error {
              Error::ManagementApi(management_api_error) => {
                let error_message = match management_api_error.error_detail {
                  ManagementApiErrorDetailKind::Raw(error) => html!(<div>{ error }</div>),
                  ManagementApiErrorDetailKind::Parsed(error_list) => error_list
                    .into_iter()
                    .map(|error| html!(<div>{ error.message }</div>))
                    .collect::<Html>(),
                };

                creation_errors_setter.set(Some(error_message));
              }
              _ => {
                let error_message = format!("{error:?}");
                creation_errors_setter.set(Some(html!(<div>{ error_message }</div>)));
              }
            }
          } else {
            on_create.emit(());
          }
        }
      })
    },
  );

  let onchange_id = use_callback(id.setter(), move |id, id_setter| {
    id_setter.set(id);
  });

  let onchange_identity = use_callback(
    identity.setter(),
    move |identity: String, identity_setter| {
      identity_setter.set(identity);
    },
  );

  let disabled = false;

  let errors = if let Some(error_mesage) = (*creation_errors).clone() {
    html!(
      <Alert title="Unable to create the policy" r#type={AlertType::Danger}>{ error_mesage }</Alert>
    )
  } else {
    html!()
  };

  html!(
    <>
      <Form {onsubmit}>
        { errors }
        <FormGroup label="ID" required=true>
          <TextInput required=true value={(*id).to_string()} onchange={onchange_id} />
        </FormGroup>
        <FormGroup label="Identity" required=true>
          <TextInput required=true value={(*identity).clone()} onchange={onchange_identity} />
        </FormGroup>
        <ActionGroup>
          <Button
            variant={ButtonVariant::Primary}
            label="Submit"
            r#type={ButtonType::Submit}
            {disabled}
          />
          <Button variant={ButtonVariant::Secondary} label="Reset" r#type={ButtonType::Reset} />
        </ActionGroup>
      </Form>
    </>
  )
}
