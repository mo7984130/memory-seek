#[macro_export]
macro_rules! id_type {
    // i64 主键 ID:序列化为字符串,反序列化只接受字符串
    ($name:ident) => {
        #[derive(
            PartialEq,
            Eq,
            PartialOrd,
            Ord,
            Hash,
            Copy,
            Clone,
            Debug,
            derive_more::Display,
            derive_more::From,
            derive_more::Into,
        )]
        #[display("{}", _0)]
        #[cfg_attr(feature = "orm", derive(sea_orm::DeriveValueType))]
        pub struct $name(pub i64);

        /// 序列化为字符串
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0.to_string())
            }
        }

        /// 反序列化只接受字符串
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                struct Visitor;

                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = $name;

                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str(concat!("a ", stringify!($name), " as a string"))
                    }

                    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<$name, E> {
                        v.parse::<$name>().map_err(E::custom)
                    }
                }

                d.deserialize_str(Visitor)
            }
        }

        impl std::str::FromStr for $name {
            type Err = std::num::ParseIntError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                s.parse::<i64>().map($name)
            }
        }
    };

    // String 主键 ID:序列化为字符串,反序列化只接受字符串
    ($name:ident, String) => {
        #[derive(
            PartialEq,
            Eq,
            Hash,
            Clone,
            Debug,
            derive_more::Display,
            derive_more::From,
            derive_more::Into,
        )]
        #[display("{}", _0)]
        #[cfg_attr(feature = "orm", derive(sea_orm::DeriveValueType))]
        pub struct $name(pub String);

        /// 序列化为字符串
        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str(&self.0)
            }
        }

        /// 反序列化只接受字符串
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                struct Visitor;

                impl<'de> serde::de::Visitor<'de> for Visitor {
                    type Value = $name;

                    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                        f.write_str(concat!("a ", stringify!($name), " as a string"))
                    }

                    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<$name, E> {
                        Ok($name(v.to_owned()))
                    }
                }

                d.deserialize_str(Visitor)
            }
        }

        impl std::str::FromStr for $name {
            type Err = std::convert::Infallible;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok($name(s.to_owned()))
            }
        }

        #[cfg(feature = "orm")]
        impl sea_orm::TryFromU64 for $name {
            fn try_from_u64(value: u64) -> Result<Self, sea_orm::DbErr> {
                Ok(Self(value.to_string()))
            }
        }
    };
}

#[macro_export]
macro_rules! verified_id {
    ($raw:ident) => {
        $crate::paste! {
            /// 已经确认存在、但未校验归属的 ID
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub struct [<Existing $raw>]($raw);

            impl [<Existing $raw>] {
                /// 只能由 domain 内的存在性校验函数构造
                pub(crate) fn new(id: $raw) -> Self {
                    Self(id)
                }

                pub fn raw(self) -> $raw {
                    self.0
                }
            }

            impl std::fmt::Display for [<Existing $raw>] {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    std::fmt::Display::fmt(&self.0, f)
                }
            }

            impl serde::Serialize for [<Existing $raw>] {
                fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
                where
                    S: serde::Serializer,
                {
                    serde::Serialize::serialize(&self.0, serializer)
                }
            }

            /// 已经确认存在且属于指定用户的 ID
            #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
            pub struct [<Owned $raw>] {
                id: $raw,
                owner: $crate::UserId,
            }

            impl [<Owned $raw>] {
                /// 只能由 domain 内的归属校验函数构造
                pub(crate) fn new(id: $raw, owner: $crate::UserId) -> Self {
                    Self { id, owner }
                }

                pub fn raw(self) -> $raw {
                    self.id
                }

                pub fn owner(&self) -> $crate::UserId {
                    self.owner
                }
            }

            impl std::fmt::Display for [<Owned $raw>] {
                fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                    std::fmt::Display::fmt(&self.id, f)
                }
            }

            impl serde::Serialize for [<Owned $raw>] {
                fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
                where
                    S: serde::Serializer,
                {
                    // 只序列化 raw id
                    serde::Serialize::serialize(&self.id, serializer)
                }
            }

            // Owned 必然 Existing
            impl From<[<Owned $raw>]> for [<Existing $raw>] {
                fn from(value: [<Owned $raw>]) -> Self {
                    Self(value.id)
                }
            }

            /// 批量已存在 ID
            #[derive(Debug, Clone, PartialEq, Eq, Hash)]
            pub struct [<Existing $raw s>](Vec<$raw>);

            impl [<Existing $raw s>] {
                pub(crate) fn new(ids: Vec<$raw>) -> Self {
                    Self(ids)
                }

                pub fn raws(&self) -> &[$raw] {
                    &self.0
                }

                pub fn len(&self) -> usize {
                    self.0.len()
                }

                pub fn is_empty(&self) -> bool {
                    self.0.is_empty()
                }
            }

            impl serde::Serialize for [<Existing $raw s>] {
                fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
                where
                    S: serde::Serializer,
                {
                    serde::Serialize::serialize(&self.0, serializer)
                }
            }

            /// 批量已存在且属于同一用户的 ID
            #[derive(Debug, Clone, PartialEq, Eq, Hash)]
            pub struct [<Owned $raw s>] {
                ids: Vec<$raw>,
                owner: $crate::UserId,
            }

            impl [<Owned $raw s>] {
                pub(crate) fn new(ids: Vec<$raw>, owner: $crate::UserId) -> Self {
                    Self { ids, owner }
                }

                pub fn raws(&self) -> &[$raw] {
                    &self.ids
                }

                pub fn owner(&self) -> $crate::UserId {
                    self.owner
                }

                pub fn len(&self) -> usize {
                    self.ids.len()
                }

                pub fn is_empty(&self) -> bool {
                    self.ids.is_empty()
                }
            }

            impl serde::Serialize for [<Owned $raw s>] {
                fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
                where
                    S: serde::Serializer,
                {
                    // 只序列化 raw id 列表
                    serde::Serialize::serialize(&self.ids, serializer)
                }
            }

            impl From<[<Owned $raw s>]> for [<Existing $raw s>] {
                fn from(value: [<Owned $raw s>]) -> Self {
                    Self(value.ids)
                }
            }
        }
    };
}
