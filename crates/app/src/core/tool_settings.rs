//! Les réglages d'un outil : sa section de `settings.toml`, lue puis rendue à l'appli quand elle change
//! (ADR 0014). L'outil décide de ce qu'elle contient.

use std::ops::{Deref, DerefMut};

use serde::{Serialize, de::DeserializeOwned};

#[cfg(test)]
#[path = "tool_settings_test.rs"]
mod tool_settings_test;

/// Une section de `settings.toml` que l'outil ne sait pas lire (RG-37).
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidSettings;

#[derive(Default)]
pub struct ToolSettings<T> {
    current: T,
    /// Tels que l'appli les connaît.
    known: T,
}

impl<T: Clone + PartialEq + Serialize + DeserializeOwned> ToolSettings<T> {
    /// Rien ne change si la section est illisible.
    pub fn load(&mut self, values: &toml::Value) -> Result<(), InvalidSettings> {
        let settings: T = values.clone().try_into().map_err(|_| InvalidSettings)?;
        self.known = settings.clone();
        self.current = settings;
        Ok(())
    }

    /// La section entière, si elle a changé depuis le dernier appel.
    pub fn changed(&mut self) -> Option<toml::Value> {
        if self.current == self.known {
            return None;
        }
        self.known = self.current.clone();
        toml::Value::try_from(&self.current).ok()
    }
}

// `Deref` : l'outil lit et change ses réglages directement, sans passer par `current`.
impl<T> Deref for ToolSettings<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.current
    }
}

impl<T> DerefMut for ToolSettings<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.current
    }
}
