/// Declares a settings enum whose values the settings file writes as text:
/// the enum, `ALL` in order, `as_str`, `parse` and `allowed`.
macro_rules! text_enum {
    (
        $(#[$meta:meta])*
        $name:ident { $($variant:ident => $text:literal),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            /// Every value, in the order the help and the hints list them.
            pub const ALL: [Self; [$($text),+].len()] = [$(Self::$variant),+];

            /// The value as the settings file writes it.
            #[must_use]
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            /// The value the text names; `None` for any other text.
            #[must_use]
            pub fn parse(text: &str) -> Option<Self> {
                Self::ALL.into_iter().find(|value| value.as_str() == text)
            }

            /// The allowed texts, in order.
            #[must_use]
            pub fn allowed() -> Vec<String> {
                Self::ALL.iter().map(|value| value.as_str().to_owned()).collect()
            }
        }
    };
}

pub(crate) use text_enum;
