// SPDX-FileCopyrightText: Johan Lager
// SPDX-License-Identifier: GPL-3.0-only

use super::labels::{component_label, mod_status_label, required_graphics_api_label};
use crate::ValueChoice;
use domain::component::Component;
use domain::graphics_api::GraphicsApi;
use domain::renodx::ModStatus;

pub fn mod_status_choices() -> Vec<ValueChoice<ModStatus>> {
    let mut choices = Vec::new();

    for status in ModStatus::ALL {
        choices.push(ValueChoice {
            value: status,
            label: mod_status_label(status),
        });
    }
    choices
}

/// The first choice stands for a game mod that requires no particular graphics API.
pub fn required_graphics_api_choices() -> Vec<ValueChoice<Option<GraphicsApi>>> {
    let mut choices = vec![ValueChoice {
        value: None,
        label: required_graphics_api_label(None),
    }];

    for graphics_api in GraphicsApi::ALL {
        choices.push(ValueChoice {
            value: Some(graphics_api),
            label: required_graphics_api_label(Some(graphics_api)),
        });
    }
    choices
}

/// The first choice is what a newly added need starts as.
pub fn component_choices() -> Vec<ValueChoice<Component>> {
    let mut choices = Vec::new();

    for component in Component::ALL {
        choices.push(ValueChoice {
            value: component,
            label: component_label(component),
        });
    }
    choices
}
