use edc_connector_client::types::participants::{ParticipantContext, ParticipantContextState};

#[derive(Clone, Debug, PartialEq)]
pub struct ParticipantItem {
  pub id: String,
  pub identity: String,
  pub state: ParticipantContextState,
}

impl From<ParticipantContext> for ParticipantItem {
  fn from(participant_context: ParticipantContext) -> Self {
    Self {
      id: participant_context.id().to_string(),
      identity: participant_context.identity().to_string(),
      state: participant_context.state().clone(),
    }
  }
}
