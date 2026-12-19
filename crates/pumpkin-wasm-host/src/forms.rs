use crate::pumpkin::plugin::forms::{CustomFormElement, Form, Host, ImageType};
use crate::state::PluginHostState;
use pumpkin_plugin_host::bedrock_clients::{BedrockForm, ButtonImage, FormButton, FormElement};

impl Host for PluginHostState {}

// A failed conversion still transfers the remaining owned text handles.
fn take_fields<T, U>(
    fields: Vec<T>,
    take: impl FnMut(T) -> wasmtime::Result<U>,
) -> wasmtime::Result<Vec<U>> {
    let mut fields = fields.into_iter().map(take);
    let result: wasmtime::Result<_> = fields.by_ref().collect();
    if result.is_err() {
        for _ in fields {}
    }
    result
}

impl Form {
    pub(crate) fn into_host(self, state: &mut PluginHostState) -> wasmtime::Result<BedrockForm> {
        match self {
            Self::Simple(form) => {
                let title = state.take(form.title);
                let content = state.take(form.content);
                let buttons = take_fields(form.buttons, |button| {
                    Ok(FormButton {
                        text: state.take(button.text)?,
                        image: button.image.map(|image| match image.type_ {
                            ImageType::Url => ButtonImage::Url(image.data),
                            ImageType::Path => ButtonImage::Path(image.data),
                        }),
                    })
                });
                Ok(BedrockForm::Simple {
                    title: title?,
                    content: content?,
                    buttons: buttons?,
                })
            }
            Self::Modal(form) => {
                let title = state.take(form.title);
                let content = state.take(form.content);
                let button1 = state.take(form.button1);
                let button2 = state.take(form.button2);
                Ok(BedrockForm::Modal {
                    title: title?,
                    content: content?,
                    button1: button1?,
                    button2: button2?,
                })
            }
            Self::Custom(form) => {
                let title = state.take(form.title);
                let elements = take_fields(form.elements, |element| {
                    Ok(match element {
                        CustomFormElement::Label(text) => FormElement::Label(state.take(text)?),
                        CustomFormElement::Toggle((text, default)) => {
                            FormElement::Toggle(state.take(text)?, default)
                        }
                        CustomFormElement::Slider((text, min, max, step, default)) => {
                            FormElement::Slider(state.take(text)?, min, max, step, default)
                        }
                        CustomFormElement::StepSlider((text, steps, default)) => {
                            FormElement::StepSlider(state.take(text)?, steps, default)
                        }
                        CustomFormElement::Dropdown((text, options, default)) => {
                            FormElement::Dropdown(state.take(text)?, options, default)
                        }
                        CustomFormElement::Input((text, placeholder, default)) => {
                            FormElement::Input(state.take(text)?, placeholder, default)
                        }
                    })
                });
                Ok(BedrockForm::Custom {
                    title: title?,
                    elements: elements?,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pumpkin::plugin::forms::CustomForm;
    use pumpkin_util::text::TextComponent;
    use wasmtime::component::Resource;

    #[test]
    fn invalid_form_field_releases_remaining_text_handles() -> wasmtime::Result<()> {
        let mut state = PluginHostState::new();
        let form = Form::Custom(CustomForm {
            title: state.add(TextComponent::text("Options"))?,
            elements: vec![
                CustomFormElement::Label(Resource::new_own(u32::MAX)),
                CustomFormElement::Toggle((state.add(TextComponent::text("Enabled"))?, false)),
            ],
        });
        assert!(form.into_host(&mut state).is_err());
        assert!(state.resource_table.is_empty());
        Ok(())
    }
}
