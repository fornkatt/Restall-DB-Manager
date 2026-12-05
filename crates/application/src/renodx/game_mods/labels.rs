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

pub(super) fn required_graphics_api_label(graphics_api: Option<GraphicsApi>) -> &'static str {
    match graphics_api {
        Some(GraphicsApi::D3d9) => "DirectX 9",
        Some(GraphicsApi::D3d10) => "DirectX 10",
        Some(GraphicsApi::D3d11) => "DirectX 11",
        Some(GraphicsApi::D3d12) => "DirectX 12",
        Some(GraphicsApi::OpenGl) => "OpenGL",
        Some(GraphicsApi::Vulkan) => "Vulkan",
        None => "None",
    }
}

pub(super) fn component_from_label(label: &str) -> Option<Component> {
    Component::ALL
        .into_iter()
        .find(|component| component_label(*component) == label)
}
