use crate::models::Participant;
use crate::services::DidResolver;
use edc_identity_hub_client::models::{DidWeb, IdentityServiceType};
use identity_metadata_client::{IdentityMetadataClient, Uuid};

const IDENTITY_METADATA_SERVICE_TYPE: &str = "IdentityMetadataService";

/// Resolves a participant from its DID: fetches the DID document, then the organization
/// referenced by its `IdentityMetadataService` service.
pub async fn resolve_participant(did: &str) -> Option<Participant> {
  let did_web = DidWeb::new(did)?;
  let identity = DidResolver::new(reqwest::Client::new())
    .resolve(&did_web)
    .await
    .inspect_err(|error| log::warn!("Unable to resolve DID {did}: {error}"))
    .ok()?;

  let service_endpoint = identity
    .get_identity_services(IdentityServiceType::Custom(
      IDENTITY_METADATA_SERVICE_TYPE.to_string(),
    ))
    .first()?
    .service_endpoint
    .clone();

  let (base_url, organization_id) = split_organization_endpoint(&service_endpoint)?;

  let organization = IdentityMetadataClient::new(base_url)
    .ok()?
    .get_organization(organization_id)
    .await
    .inspect_err(|error| {
      log::warn!("Unable to fetch identity metadata of {did} at {service_endpoint}: {error}")
    })
    .ok()?;

  Some(Participant {
    did: did.to_string(),
    name: organization.name,
    logo: organization.logo,
  })
}

/// Splits `<base>/organizations/<uuid>` into the service base URL and the organization id.
fn split_organization_endpoint(service_endpoint: &str) -> Option<(&str, Uuid)> {
  let (base_url, organization_id) = service_endpoint
    .trim_end_matches('/')
    .rsplit_once("/organizations/")?;

  Some((base_url, Uuid::parse_str(organization_id).ok()?))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn split_organization_endpoint_parses_base_and_id() {
    let (base_url, id) = split_organization_endpoint(
      "https://identity-metadata.example.com/organizations/a94986c5-926c-49ef-abeb-eb5adbc8c06a",
    )
    .unwrap();
    assert_eq!(base_url, "https://identity-metadata.example.com");
    assert_eq!(id.to_string(), "a94986c5-926c-49ef-abeb-eb5adbc8c06a");
  }

  #[test]
  fn split_organization_endpoint_rejects_other_urls() {
    assert!(split_organization_endpoint("https://example.com/foo").is_none());
    assert!(split_organization_endpoint("https://example.com/organizations/not-a-uuid").is_none());
  }
}
