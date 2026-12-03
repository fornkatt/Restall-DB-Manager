// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use domain::component::Component;
use domain::graphics_api::GraphicsApi;
use domain::renodx::ModStatus;

pub(super) fn component_label(component: Component) -> &'static str {
    match component {
        Component::ReFramework => "REFramework",
        Component::DxvkSource1ReShadeProxy => "Source 1 DXVK proxy",
    }
}

pub(super) fn mod_status_label(status: ModStatus) -> &'static str {
    match status {
        ModStatus::Working => "Working",
        ModStatus::WorkInProgress => "Work in progress",
    }
}

pub(super) fn graphics_api_label(graphics_api: GraphicsApi) -> &'static str {
    match graphics_api {
        GraphicsApi::D3d9 => "DirectX 9",
        GraphicsApi::D3d10 => "DirectX 10",
        GraphicsApi::D3d11 => "DirectX 11",
        GraphicsApi::D3d12 => "DirectX 12",
        GraphicsApi::OpenGl => "OpenGL",
        GraphicsApi::Vulkan => "Vulkan",
    }
}

pub(super) fn component_from_label(label: &str) -> Option<Component> {
    Component::ALL
        .into_iter()
        .find(|component| component_label(*component) == label)
}

pub(super) fn mod_status_from_label(label: &str) -> Option<ModStatus> {
    ModStatus::ALL
        .into_iter()
        .find(|status| mod_status_label(*status) == label)
}

pub(super) fn graphics_api_from_label(label: &str) -> Option<GraphicsApi> {
    GraphicsApi::ALL
        .into_iter()
        .find(|graphics_api| graphics_api_label(*graphics_api) == label)
}
