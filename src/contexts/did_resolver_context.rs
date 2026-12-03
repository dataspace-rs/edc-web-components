use crate::models::Participant;
use crate::services::resolve_participant;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use yew::platform::spawn_local;
use yew::prelude::*;

/// Participants resolved from their DID document and Identity Metadata Service.
/// `None` means the resolution failed: it is not retried.
#[derive(Clone, Default, PartialEq)]
struct ResolvedParticipants(Rc<HashMap<String, Option<Participant>>>);

struct ResolvedParticipant {
  did: String,
  participant: Option<Participant>,
}

impl Reducible for ResolvedParticipants {
  type Action = ResolvedParticipant;

  fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
    let mut resolved = (*self.0).clone();
    resolved.insert(action.did, action.participant);
    Rc::new(Self(Rc::new(resolved)))
  }
}

#[derive(Clone, PartialEq)]
pub struct DidResolverState {
  participants: Vec<Participant>,
  resolved: ResolvedParticipants,
  resolve: Callback<String>,
}

impl DidResolverState {
  /// The participant from the configured list, else from the resolution cache.
  pub fn participant(&self, participant_did: &str) -> Option<&Participant> {
    self
      .participants
      .iter()
      .find(|participant| participant.did == participant_did)
      .or_else(|| self.resolved.0.get(participant_did)?.as_ref())
  }

  /// Fetches the participant from its DID document and Identity Metadata Service, when it is
  /// neither in the configured list nor already resolved (or being resolved).
  pub fn resolve(&self, participant_did: &str) {
    let known = self
      .participants
      .iter()
      .any(|participant| participant.did == participant_did)
      || self.resolved.0.contains_key(participant_did);

    if !known {
      self.resolve.emit(participant_did.to_string());
    }
  }
}

#[derive(Properties, PartialEq)]
pub struct DidResolverContextProviderProps {
  #[prop_or_default]
  pub children: Html,
  pub participants: Vec<Participant>,
}

#[component]
pub fn DidResolverContextProvider(props: &DidResolverContextProviderProps) -> Html {
  let resolved = use_reducer(ResolvedParticipants::default);
  // DIDs already requested, so a DID is fetched only once even before its result is stored.
  let requested = use_mut_ref(HashSet::<String>::new);

  let resolve = {
    let dispatcher = resolved.dispatcher();
    use_callback(
      requested,
      move |did: String, requested: &Rc<RefCell<HashSet<String>>>| {
        if !requested.borrow_mut().insert(did.clone()) {
          return;
        }

        let dispatcher = dispatcher.clone();
        spawn_local(async move {
          let participant = resolve_participant(&did).await;
          dispatcher.dispatch(ResolvedParticipant { did, participant });
        });
      },
    )
  };

  let context = DidResolverState {
    participants: props.participants.clone(),
    resolved: (*resolved).clone(),
    resolve,
  };

  html! {
    <ContextProvider<DidResolverState> {context}>
      { props.children.clone() }
    </ContextProvider<DidResolverState>>
  }
}

#[hook]
pub fn use_did_resolver_context() -> Option<DidResolverState> {
  use_context::<DidResolverState>()
}
