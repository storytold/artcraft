use fal_client::requests::api::mesh::image::meshy_v7p1_image_to_mesh::api::MeshyV7p1ImageToMeshRequest;
use fal_client::requests::api::mesh::text::meshy_v7p1_text_to_mesh::api::MeshyV7p1TextToMeshRequest;

use crate::client::router_fal_client::RouterFalClient;
use crate::errors::artcraft_router_error::ArtcraftRouterError;
use crate::generate::generate_mesh::generate_mesh_response::GenerateMeshResponse;
use crate::generate::generate_mesh::providers::fal::hunyuan3d_3::request::send_fal_mesh_request;

#[derive(Clone, Debug)]
pub enum FalMeshyV7p1RequestState {
  Text(MeshyV7p1TextToMeshRequest),
  Image(MeshyV7p1ImageToMeshRequest),
}

impl FalMeshyV7p1RequestState {
  pub async fn send(&self, client: &RouterFalClient) -> Result<GenerateMeshResponse, ArtcraftRouterError> {
    match self {
      Self::Text(request) => send_fal_mesh_request(request, client).await,
      Self::Image(request) => send_fal_mesh_request(request, client).await,
    }
  }
}
