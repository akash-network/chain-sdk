// @generated
impl serde::Serialize for Cpu {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.quantity.is_some() {
            len += 1;
        }
        if !self.info.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.CPU", len)?;
        if let Some(v) = self.quantity.as_ref() {
            struct_ser.serialize_field("quantity", v)?;
        }
        if !self.info.is_empty() {
            struct_ser.serialize_field("info", &self.info)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Cpu {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "quantity",
            "info",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Quantity,
            Info,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "quantity" => Ok(GeneratedField::Quantity),
                            "info" => Ok(GeneratedField::Info),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Cpu;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.CPU")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Cpu, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut quantity__ = None;
                let mut info__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Quantity => {
                            if quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quantity"));
                            }
                            quantity__ = map_.next_value()?;
                        }
                        GeneratedField::Info => {
                            if info__.is_some() {
                                return Err(serde::de::Error::duplicate_field("info"));
                            }
                            info__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Cpu {
                    quantity: quantity__,
                    info: info__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.CPU", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for CpuInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.id.is_empty() {
            len += 1;
        }
        if !self.vendor.is_empty() {
            len += 1;
        }
        if !self.model.is_empty() {
            len += 1;
        }
        if self.vcores != 0 {
            len += 1;
        }
        if !self.arch.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.CPUInfo", len)?;
        if !self.id.is_empty() {
            struct_ser.serialize_field("id", &self.id)?;
        }
        if !self.vendor.is_empty() {
            struct_ser.serialize_field("vendor", &self.vendor)?;
        }
        if !self.model.is_empty() {
            struct_ser.serialize_field("model", &self.model)?;
        }
        if self.vcores != 0 {
            struct_ser.serialize_field("vcores", &self.vcores)?;
        }
        if !self.arch.is_empty() {
            struct_ser.serialize_field("arch", &self.arch)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for CpuInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "id",
            "vendor",
            "model",
            "vcores",
            "arch",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Id,
            Vendor,
            Model,
            Vcores,
            Arch,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "id" => Ok(GeneratedField::Id),
                            "vendor" => Ok(GeneratedField::Vendor),
                            "model" => Ok(GeneratedField::Model),
                            "vcores" => Ok(GeneratedField::Vcores),
                            "arch" => Ok(GeneratedField::Arch),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = CpuInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.CPUInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<CpuInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut id__ = None;
                let mut vendor__ = None;
                let mut model__ = None;
                let mut vcores__ = None;
                let mut arch__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Id => {
                            if id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("id"));
                            }
                            id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Vendor => {
                            if vendor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vendor"));
                            }
                            vendor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Model => {
                            if model__.is_some() {
                                return Err(serde::de::Error::duplicate_field("model"));
                            }
                            model__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Vcores => {
                            if vcores__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vcores"));
                            }
                            vcores__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Arch => {
                            if arch__.is_some() {
                                return Err(serde::de::Error::duplicate_field("arch"));
                            }
                            arch__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(CpuInfo {
                    id: id__.unwrap_or_default(),
                    vendor: vendor__.unwrap_or_default(),
                    model: model__.unwrap_or_default(),
                    vcores: vcores__.unwrap_or_default(),
                    arch: arch__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.CPUInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Cluster {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.nodes.is_empty() {
            len += 1;
        }
        if !self.storage.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.Cluster", len)?;
        if !self.nodes.is_empty() {
            struct_ser.serialize_field("nodes", &self.nodes)?;
        }
        if !self.storage.is_empty() {
            struct_ser.serialize_field("storage", &self.storage)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Cluster {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "nodes",
            "storage",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Nodes,
            Storage,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "nodes" => Ok(GeneratedField::Nodes),
                            "storage" => Ok(GeneratedField::Storage),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Cluster;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.Cluster")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Cluster, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut nodes__ = None;
                let mut storage__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Nodes => {
                            if nodes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nodes"));
                            }
                            nodes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Storage => {
                            if storage__.is_some() {
                                return Err(serde::de::Error::duplicate_field("storage"));
                            }
                            storage__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Cluster {
                    nodes: nodes__.unwrap_or_default(),
                    storage: storage__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.Cluster", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Gpu {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.quantity.is_some() {
            len += 1;
        }
        if !self.info.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.GPU", len)?;
        if let Some(v) = self.quantity.as_ref() {
            struct_ser.serialize_field("quantity", v)?;
        }
        if !self.info.is_empty() {
            struct_ser.serialize_field("info", &self.info)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Gpu {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "quantity",
            "info",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Quantity,
            Info,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "quantity" => Ok(GeneratedField::Quantity),
                            "info" => Ok(GeneratedField::Info),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Gpu;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.GPU")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Gpu, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut quantity__ = None;
                let mut info__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Quantity => {
                            if quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quantity"));
                            }
                            quantity__ = map_.next_value()?;
                        }
                        GeneratedField::Info => {
                            if info__.is_some() {
                                return Err(serde::de::Error::duplicate_field("info"));
                            }
                            info__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Gpu {
                    quantity: quantity__,
                    info: info__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.GPU", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GpuInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.vendor.is_empty() {
            len += 1;
        }
        if !self.vendor_id.is_empty() {
            len += 1;
        }
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.modelid.is_empty() {
            len += 1;
        }
        if !self.interface.is_empty() {
            len += 1;
        }
        if !self.memory_size.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.GPUInfo", len)?;
        if !self.vendor.is_empty() {
            struct_ser.serialize_field("vendor", &self.vendor)?;
        }
        if !self.vendor_id.is_empty() {
            struct_ser.serialize_field("vendorId", &self.vendor_id)?;
        }
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.modelid.is_empty() {
            struct_ser.serialize_field("modelid", &self.modelid)?;
        }
        if !self.interface.is_empty() {
            struct_ser.serialize_field("interface", &self.interface)?;
        }
        if !self.memory_size.is_empty() {
            struct_ser.serialize_field("memorySize", &self.memory_size)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GpuInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vendor",
            "vendor_id",
            "vendorId",
            "name",
            "modelid",
            "interface",
            "memory_size",
            "memorySize",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Vendor,
            VendorId,
            Name,
            Modelid,
            Interface,
            MemorySize,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "vendor" => Ok(GeneratedField::Vendor),
                            "vendorId" | "vendor_id" => Ok(GeneratedField::VendorId),
                            "name" => Ok(GeneratedField::Name),
                            "modelid" => Ok(GeneratedField::Modelid),
                            "interface" => Ok(GeneratedField::Interface),
                            "memorySize" | "memory_size" => Ok(GeneratedField::MemorySize),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GpuInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.GPUInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GpuInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vendor__ = None;
                let mut vendor_id__ = None;
                let mut name__ = None;
                let mut modelid__ = None;
                let mut interface__ = None;
                let mut memory_size__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Vendor => {
                            if vendor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vendor"));
                            }
                            vendor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VendorId => {
                            if vendor_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vendorId"));
                            }
                            vendor_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Modelid => {
                            if modelid__.is_some() {
                                return Err(serde::de::Error::duplicate_field("modelid"));
                            }
                            modelid__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Interface => {
                            if interface__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interface"));
                            }
                            interface__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MemorySize => {
                            if memory_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memorySize"));
                            }
                            memory_size__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(GpuInfo {
                    vendor: vendor__.unwrap_or_default(),
                    vendor_id: vendor_id__.unwrap_or_default(),
                    name: name__.unwrap_or_default(),
                    modelid: modelid__.unwrap_or_default(),
                    interface: interface__.unwrap_or_default(),
                    memory_size: memory_size__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.GPUInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetCommittedInventorySnapshotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshot_hash.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.GetCommittedInventorySnapshotRequest", len)?;
        if !self.snapshot_hash.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshotHash", pbjson::private::base64::encode(&self.snapshot_hash).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetCommittedInventorySnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot_hash",
            "snapshotHash",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SnapshotHash,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "snapshotHash" | "snapshot_hash" => Ok(GeneratedField::SnapshotHash),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetCommittedInventorySnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.GetCommittedInventorySnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetCommittedInventorySnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot_hash__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SnapshotHash => {
                            if snapshot_hash__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotHash"));
                            }
                            snapshot_hash__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(GetCommittedInventorySnapshotRequest {
                    snapshot_hash: snapshot_hash__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.GetCommittedInventorySnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetCommittedInventorySnapshotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshot_payload.is_empty() {
            len += 1;
        }
        if !self.signature.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.snapshot_hash.is_empty() {
            len += 1;
        }
        if self.posted_at.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.GetCommittedInventorySnapshotResponse", len)?;
        if !self.snapshot_payload.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshotPayload", pbjson::private::base64::encode(&self.snapshot_payload).as_str())?;
        }
        if !self.signature.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("signature", pbjson::private::base64::encode(&self.signature).as_str())?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.snapshot_hash.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshotHash", pbjson::private::base64::encode(&self.snapshot_hash).as_str())?;
        }
        if let Some(v) = self.posted_at.as_ref() {
            struct_ser.serialize_field("postedAt", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetCommittedInventorySnapshotResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot_payload",
            "snapshotPayload",
            "signature",
            "provider",
            "snapshot_hash",
            "snapshotHash",
            "posted_at",
            "postedAt",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SnapshotPayload,
            Signature,
            Provider,
            SnapshotHash,
            PostedAt,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "snapshotPayload" | "snapshot_payload" => Ok(GeneratedField::SnapshotPayload),
                            "signature" => Ok(GeneratedField::Signature),
                            "provider" => Ok(GeneratedField::Provider),
                            "snapshotHash" | "snapshot_hash" => Ok(GeneratedField::SnapshotHash),
                            "postedAt" | "posted_at" => Ok(GeneratedField::PostedAt),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetCommittedInventorySnapshotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.GetCommittedInventorySnapshotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetCommittedInventorySnapshotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot_payload__ = None;
                let mut signature__ = None;
                let mut provider__ = None;
                let mut snapshot_hash__ = None;
                let mut posted_at__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SnapshotPayload => {
                            if snapshot_payload__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotPayload"));
                            }
                            snapshot_payload__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Signature => {
                            if signature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signature"));
                            }
                            signature__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotHash => {
                            if snapshot_hash__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotHash"));
                            }
                            snapshot_hash__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::PostedAt => {
                            if posted_at__.is_some() {
                                return Err(serde::de::Error::duplicate_field("postedAt"));
                            }
                            posted_at__ = map_.next_value()?;
                        }
                    }
                }
                Ok(GetCommittedInventorySnapshotResponse {
                    snapshot_payload: snapshot_payload__.unwrap_or_default(),
                    signature: signature__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    snapshot_hash: snapshot_hash__.unwrap_or_default(),
                    posted_at: posted_at__,
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.GetCommittedInventorySnapshotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetInventorySnapshotRequest {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.nonce.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.GetInventorySnapshotRequest", len)?;
        if !self.nonce.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("nonce", pbjson::private::base64::encode(&self.nonce).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetInventorySnapshotRequest {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "nonce",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Nonce,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "nonce" => Ok(GeneratedField::Nonce),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetInventorySnapshotRequest;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.GetInventorySnapshotRequest")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetInventorySnapshotRequest, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut nonce__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Nonce => {
                            if nonce__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nonce"));
                            }
                            nonce__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(GetInventorySnapshotRequest {
                    nonce: nonce__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.GetInventorySnapshotRequest", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for GetInventorySnapshotResponse {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.snapshot_payload.is_empty() {
            len += 1;
        }
        if !self.signature.is_empty() {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.GetInventorySnapshotResponse", len)?;
        if !self.snapshot_payload.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("snapshotPayload", pbjson::private::base64::encode(&self.snapshot_payload).as_str())?;
        }
        if !self.signature.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("signature", pbjson::private::base64::encode(&self.signature).as_str())?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for GetInventorySnapshotResponse {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "snapshot_payload",
            "snapshotPayload",
            "signature",
            "provider",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SnapshotPayload,
            Signature,
            Provider,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "snapshotPayload" | "snapshot_payload" => Ok(GeneratedField::SnapshotPayload),
                            "signature" => Ok(GeneratedField::Signature),
                            "provider" => Ok(GeneratedField::Provider),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = GetInventorySnapshotResponse;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.GetInventorySnapshotResponse")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<GetInventorySnapshotResponse, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut snapshot_payload__ = None;
                let mut signature__ = None;
                let mut provider__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SnapshotPayload => {
                            if snapshot_payload__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotPayload"));
                            }
                            snapshot_payload__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Signature => {
                            if signature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signature"));
                            }
                            signature__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(GetInventorySnapshotResponse {
                    snapshot_payload: snapshot_payload__.unwrap_or_default(),
                    signature: signature__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.GetInventorySnapshotResponse", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Memory {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.quantity.is_some() {
            len += 1;
        }
        if !self.info.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.Memory", len)?;
        if let Some(v) = self.quantity.as_ref() {
            struct_ser.serialize_field("quantity", v)?;
        }
        if !self.info.is_empty() {
            struct_ser.serialize_field("info", &self.info)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Memory {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "quantity",
            "info",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Quantity,
            Info,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "quantity" => Ok(GeneratedField::Quantity),
                            "info" => Ok(GeneratedField::Info),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Memory;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.Memory")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Memory, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut quantity__ = None;
                let mut info__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Quantity => {
                            if quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quantity"));
                            }
                            quantity__ = map_.next_value()?;
                        }
                        GeneratedField::Info => {
                            if info__.is_some() {
                                return Err(serde::de::Error::duplicate_field("info"));
                            }
                            info__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Memory {
                    quantity: quantity__,
                    info: info__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.Memory", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for MemoryInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.vendor.is_empty() {
            len += 1;
        }
        if !self.r#type.is_empty() {
            len += 1;
        }
        if !self.total_size.is_empty() {
            len += 1;
        }
        if !self.speed.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.MemoryInfo", len)?;
        if !self.vendor.is_empty() {
            struct_ser.serialize_field("vendor", &self.vendor)?;
        }
        if !self.r#type.is_empty() {
            struct_ser.serialize_field("type", &self.r#type)?;
        }
        if !self.total_size.is_empty() {
            struct_ser.serialize_field("totalSize", &self.total_size)?;
        }
        if !self.speed.is_empty() {
            struct_ser.serialize_field("speed", &self.speed)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for MemoryInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "vendor",
            "type",
            "total_size",
            "totalSize",
            "speed",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Vendor,
            Type,
            TotalSize,
            Speed,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "vendor" => Ok(GeneratedField::Vendor),
                            "type" => Ok(GeneratedField::Type),
                            "totalSize" | "total_size" => Ok(GeneratedField::TotalSize),
                            "speed" => Ok(GeneratedField::Speed),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = MemoryInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.MemoryInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<MemoryInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut vendor__ = None;
                let mut r#type__ = None;
                let mut total_size__ = None;
                let mut speed__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Vendor => {
                            if vendor__.is_some() {
                                return Err(serde::de::Error::duplicate_field("vendor"));
                            }
                            vendor__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Type => {
                            if r#type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("type"));
                            }
                            r#type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::TotalSize => {
                            if total_size__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalSize"));
                            }
                            total_size__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Speed => {
                            if speed__.is_some() {
                                return Err(serde::de::Error::duplicate_field("speed"));
                            }
                            speed__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(MemoryInfo {
                    vendor: vendor__.unwrap_or_default(),
                    r#type: r#type__.unwrap_or_default(),
                    total_size: total_size__.unwrap_or_default(),
                    speed: speed__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.MemoryInfo", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Node {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if self.resources.is_some() {
            len += 1;
        }
        if self.capabilities.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.Node", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if let Some(v) = self.resources.as_ref() {
            struct_ser.serialize_field("resources", v)?;
        }
        if let Some(v) = self.capabilities.as_ref() {
            struct_ser.serialize_field("capabilities", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Node {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "resources",
            "capabilities",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Resources,
            Capabilities,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "resources" => Ok(GeneratedField::Resources),
                            "capabilities" => Ok(GeneratedField::Capabilities),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Node;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.Node")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Node, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut resources__ = None;
                let mut capabilities__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Resources => {
                            if resources__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resources"));
                            }
                            resources__ = map_.next_value()?;
                        }
                        GeneratedField::Capabilities => {
                            if capabilities__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capabilities"));
                            }
                            capabilities__ = map_.next_value()?;
                        }
                    }
                }
                Ok(Node {
                    name: name__.unwrap_or_default(),
                    resources: resources__,
                    capabilities: capabilities__,
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.Node", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NodeCapabilities {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.storage_classes.is_empty() {
            len += 1;
        }
        if !self.interconnect_resource_name.is_empty() {
            len += 1;
        }
        if !self.interconnect_fabric.is_empty() {
            len += 1;
        }
        if !self.nccl_hca_prefixes.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.NodeCapabilities", len)?;
        if !self.storage_classes.is_empty() {
            struct_ser.serialize_field("storageClasses", &self.storage_classes)?;
        }
        if !self.interconnect_resource_name.is_empty() {
            struct_ser.serialize_field("interconnectResourceName", &self.interconnect_resource_name)?;
        }
        if !self.interconnect_fabric.is_empty() {
            struct_ser.serialize_field("interconnectFabric", &self.interconnect_fabric)?;
        }
        if !self.nccl_hca_prefixes.is_empty() {
            struct_ser.serialize_field("ncclHcaPrefixes", &self.nccl_hca_prefixes)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NodeCapabilities {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "storage_classes",
            "storageClasses",
            "interconnect_resource_name",
            "interconnectResourceName",
            "interconnect_fabric",
            "interconnectFabric",
            "nccl_hca_prefixes",
            "ncclHcaPrefixes",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            StorageClasses,
            InterconnectResourceName,
            InterconnectFabric,
            NcclHcaPrefixes,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "storageClasses" | "storage_classes" => Ok(GeneratedField::StorageClasses),
                            "interconnectResourceName" | "interconnect_resource_name" => Ok(GeneratedField::InterconnectResourceName),
                            "interconnectFabric" | "interconnect_fabric" => Ok(GeneratedField::InterconnectFabric),
                            "ncclHcaPrefixes" | "nccl_hca_prefixes" => Ok(GeneratedField::NcclHcaPrefixes),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NodeCapabilities;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.NodeCapabilities")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NodeCapabilities, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut storage_classes__ = None;
                let mut interconnect_resource_name__ = None;
                let mut interconnect_fabric__ = None;
                let mut nccl_hca_prefixes__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::StorageClasses => {
                            if storage_classes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("storageClasses"));
                            }
                            storage_classes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InterconnectResourceName => {
                            if interconnect_resource_name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interconnectResourceName"));
                            }
                            interconnect_resource_name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::InterconnectFabric => {
                            if interconnect_fabric__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interconnectFabric"));
                            }
                            interconnect_fabric__ = Some(map_.next_value()?);
                        }
                        GeneratedField::NcclHcaPrefixes => {
                            if nccl_hca_prefixes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ncclHcaPrefixes"));
                            }
                            nccl_hca_prefixes__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(NodeCapabilities {
                    storage_classes: storage_classes__.unwrap_or_default(),
                    interconnect_resource_name: interconnect_resource_name__.unwrap_or_default(),
                    interconnect_fabric: interconnect_fabric__.unwrap_or_default(),
                    nccl_hca_prefixes: nccl_hca_prefixes__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.NodeCapabilities", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for NodeResources {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.cpu.is_some() {
            len += 1;
        }
        if self.memory.is_some() {
            len += 1;
        }
        if self.gpu.is_some() {
            len += 1;
        }
        if self.ephemeral_storage.is_some() {
            len += 1;
        }
        if self.volumes_attached.is_some() {
            len += 1;
        }
        if self.volumes_mounted.is_some() {
            len += 1;
        }
        if self.gpu_interconnect.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.NodeResources", len)?;
        if let Some(v) = self.cpu.as_ref() {
            struct_ser.serialize_field("cpu", v)?;
        }
        if let Some(v) = self.memory.as_ref() {
            struct_ser.serialize_field("memory", v)?;
        }
        if let Some(v) = self.gpu.as_ref() {
            struct_ser.serialize_field("gpu", v)?;
        }
        if let Some(v) = self.ephemeral_storage.as_ref() {
            struct_ser.serialize_field("ephemeralStorage", v)?;
        }
        if let Some(v) = self.volumes_attached.as_ref() {
            struct_ser.serialize_field("volumesAttached", v)?;
        }
        if let Some(v) = self.volumes_mounted.as_ref() {
            struct_ser.serialize_field("volumesMounted", v)?;
        }
        if let Some(v) = self.gpu_interconnect.as_ref() {
            struct_ser.serialize_field("gpuInterconnect", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for NodeResources {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "cpu",
            "memory",
            "gpu",
            "ephemeral_storage",
            "ephemeralStorage",
            "volumes_attached",
            "volumesAttached",
            "volumes_mounted",
            "volumesMounted",
            "gpu_interconnect",
            "gpuInterconnect",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Cpu,
            Memory,
            Gpu,
            EphemeralStorage,
            VolumesAttached,
            VolumesMounted,
            GpuInterconnect,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "cpu" => Ok(GeneratedField::Cpu),
                            "memory" => Ok(GeneratedField::Memory),
                            "gpu" => Ok(GeneratedField::Gpu),
                            "ephemeralStorage" | "ephemeral_storage" => Ok(GeneratedField::EphemeralStorage),
                            "volumesAttached" | "volumes_attached" => Ok(GeneratedField::VolumesAttached),
                            "volumesMounted" | "volumes_mounted" => Ok(GeneratedField::VolumesMounted),
                            "gpuInterconnect" | "gpu_interconnect" => Ok(GeneratedField::GpuInterconnect),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = NodeResources;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.NodeResources")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<NodeResources, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut cpu__ = None;
                let mut memory__ = None;
                let mut gpu__ = None;
                let mut ephemeral_storage__ = None;
                let mut volumes_attached__ = None;
                let mut volumes_mounted__ = None;
                let mut gpu_interconnect__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Cpu => {
                            if cpu__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cpu"));
                            }
                            cpu__ = map_.next_value()?;
                        }
                        GeneratedField::Memory => {
                            if memory__.is_some() {
                                return Err(serde::de::Error::duplicate_field("memory"));
                            }
                            memory__ = map_.next_value()?;
                        }
                        GeneratedField::Gpu => {
                            if gpu__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gpu"));
                            }
                            gpu__ = map_.next_value()?;
                        }
                        GeneratedField::EphemeralStorage => {
                            if ephemeral_storage__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ephemeralStorage"));
                            }
                            ephemeral_storage__ = map_.next_value()?;
                        }
                        GeneratedField::VolumesAttached => {
                            if volumes_attached__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volumesAttached"));
                            }
                            volumes_attached__ = map_.next_value()?;
                        }
                        GeneratedField::VolumesMounted => {
                            if volumes_mounted__.is_some() {
                                return Err(serde::de::Error::duplicate_field("volumesMounted"));
                            }
                            volumes_mounted__ = map_.next_value()?;
                        }
                        GeneratedField::GpuInterconnect => {
                            if gpu_interconnect__.is_some() {
                                return Err(serde::de::Error::duplicate_field("gpuInterconnect"));
                            }
                            gpu_interconnect__ = map_.next_value()?;
                        }
                    }
                }
                Ok(NodeResources {
                    cpu: cpu__,
                    memory: memory__,
                    gpu: gpu__,
                    ephemeral_storage: ephemeral_storage__,
                    volumes_attached: volumes_attached__,
                    volumes_mounted: volumes_mounted__,
                    gpu_interconnect: gpu_interconnect__,
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.NodeResources", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for ResourcePair {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.allocatable.is_some() {
            len += 1;
        }
        if self.allocated.is_some() {
            len += 1;
        }
        if !self.attributes.is_empty() {
            len += 1;
        }
        if self.capacity.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.ResourcePair", len)?;
        if let Some(v) = self.allocatable.as_ref() {
            struct_ser.serialize_field("allocatable", v)?;
        }
        if let Some(v) = self.allocated.as_ref() {
            struct_ser.serialize_field("allocated", v)?;
        }
        if !self.attributes.is_empty() {
            struct_ser.serialize_field("attributes", &self.attributes)?;
        }
        if let Some(v) = self.capacity.as_ref() {
            struct_ser.serialize_field("capacity", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for ResourcePair {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "allocatable",
            "allocated",
            "attributes",
            "capacity",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Allocatable,
            Allocated,
            Attributes,
            Capacity,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "allocatable" => Ok(GeneratedField::Allocatable),
                            "allocated" => Ok(GeneratedField::Allocated),
                            "attributes" => Ok(GeneratedField::Attributes),
                            "capacity" => Ok(GeneratedField::Capacity),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ResourcePair;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.ResourcePair")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<ResourcePair, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut allocatable__ = None;
                let mut allocated__ = None;
                let mut attributes__ = None;
                let mut capacity__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Allocatable => {
                            if allocatable__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allocatable"));
                            }
                            allocatable__ = map_.next_value()?;
                        }
                        GeneratedField::Allocated => {
                            if allocated__.is_some() {
                                return Err(serde::de::Error::duplicate_field("allocated"));
                            }
                            allocated__ = map_.next_value()?;
                        }
                        GeneratedField::Attributes => {
                            if attributes__.is_some() {
                                return Err(serde::de::Error::duplicate_field("attributes"));
                            }
                            attributes__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Capacity => {
                            if capacity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("capacity"));
                            }
                            capacity__ = map_.next_value()?;
                        }
                    }
                }
                Ok(ResourcePair {
                    allocatable: allocatable__,
                    allocated: allocated__,
                    attributes: attributes__.unwrap_or_default(),
                    capacity: capacity__,
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.ResourcePair", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SnapshotEvidenceSection {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.payload.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.SnapshotEvidenceSection", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.payload.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("payload", pbjson::private::base64::encode(&self.payload).as_str())?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SnapshotEvidenceSection {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "payload",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            Payload,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "payload" => Ok(GeneratedField::Payload),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SnapshotEvidenceSection;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.SnapshotEvidenceSection")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SnapshotEvidenceSection, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut payload__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Payload => {
                            if payload__.is_some() {
                                return Err(serde::de::Error::duplicate_field("payload"));
                            }
                            payload__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                    }
                }
                Ok(SnapshotEvidenceSection {
                    name: name__.unwrap_or_default(),
                    payload: payload__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.SnapshotEvidenceSection", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SnapshotPayload {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.schema_version != 0 {
            len += 1;
        }
        if !self.provider.is_empty() {
            len += 1;
        }
        if !self.chain_id.is_empty() {
            len += 1;
        }
        if !self.nonce.is_empty() {
            len += 1;
        }
        if self.timestamp.is_some() {
            len += 1;
        }
        if self.cluster.is_some() {
            len += 1;
        }
        if self.resource_summary.is_some() {
            len += 1;
        }
        if !self.evidence_sections.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.SnapshotPayload", len)?;
        if self.schema_version != 0 {
            struct_ser.serialize_field("schemaVersion", &self.schema_version)?;
        }
        if !self.provider.is_empty() {
            struct_ser.serialize_field("provider", &self.provider)?;
        }
        if !self.chain_id.is_empty() {
            struct_ser.serialize_field("chainId", &self.chain_id)?;
        }
        if !self.nonce.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("nonce", pbjson::private::base64::encode(&self.nonce).as_str())?;
        }
        if let Some(v) = self.timestamp.as_ref() {
            struct_ser.serialize_field("timestamp", v)?;
        }
        if let Some(v) = self.cluster.as_ref() {
            struct_ser.serialize_field("cluster", v)?;
        }
        if let Some(v) = self.resource_summary.as_ref() {
            struct_ser.serialize_field("resourceSummary", v)?;
        }
        if !self.evidence_sections.is_empty() {
            struct_ser.serialize_field("evidenceSections", &self.evidence_sections)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SnapshotPayload {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "schema_version",
            "schemaVersion",
            "provider",
            "chain_id",
            "chainId",
            "nonce",
            "timestamp",
            "cluster",
            "resource_summary",
            "resourceSummary",
            "evidence_sections",
            "evidenceSections",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            SchemaVersion,
            Provider,
            ChainId,
            Nonce,
            Timestamp,
            Cluster,
            ResourceSummary,
            EvidenceSections,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "schemaVersion" | "schema_version" => Ok(GeneratedField::SchemaVersion),
                            "provider" => Ok(GeneratedField::Provider),
                            "chainId" | "chain_id" => Ok(GeneratedField::ChainId),
                            "nonce" => Ok(GeneratedField::Nonce),
                            "timestamp" => Ok(GeneratedField::Timestamp),
                            "cluster" => Ok(GeneratedField::Cluster),
                            "resourceSummary" | "resource_summary" => Ok(GeneratedField::ResourceSummary),
                            "evidenceSections" | "evidence_sections" => Ok(GeneratedField::EvidenceSections),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SnapshotPayload;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.SnapshotPayload")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SnapshotPayload, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut schema_version__ = None;
                let mut provider__ = None;
                let mut chain_id__ = None;
                let mut nonce__ = None;
                let mut timestamp__ = None;
                let mut cluster__ = None;
                let mut resource_summary__ = None;
                let mut evidence_sections__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::SchemaVersion => {
                            if schema_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("schemaVersion"));
                            }
                            schema_version__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Provider => {
                            if provider__.is_some() {
                                return Err(serde::de::Error::duplicate_field("provider"));
                            }
                            provider__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChainId => {
                            if chain_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("chainId"));
                            }
                            chain_id__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Nonce => {
                            if nonce__.is_some() {
                                return Err(serde::de::Error::duplicate_field("nonce"));
                            }
                            nonce__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Timestamp => {
                            if timestamp__.is_some() {
                                return Err(serde::de::Error::duplicate_field("timestamp"));
                            }
                            timestamp__ = map_.next_value()?;
                        }
                        GeneratedField::Cluster => {
                            if cluster__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cluster"));
                            }
                            cluster__ = map_.next_value()?;
                        }
                        GeneratedField::ResourceSummary => {
                            if resource_summary__.is_some() {
                                return Err(serde::de::Error::duplicate_field("resourceSummary"));
                            }
                            resource_summary__ = map_.next_value()?;
                        }
                        GeneratedField::EvidenceSections => {
                            if evidence_sections__.is_some() {
                                return Err(serde::de::Error::duplicate_field("evidenceSections"));
                            }
                            evidence_sections__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(SnapshotPayload {
                    schema_version: schema_version__.unwrap_or_default(),
                    provider: provider__.unwrap_or_default(),
                    chain_id: chain_id__.unwrap_or_default(),
                    nonce: nonce__.unwrap_or_default(),
                    timestamp: timestamp__,
                    cluster: cluster__,
                    resource_summary: resource_summary__,
                    evidence_sections: evidence_sections__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.SnapshotPayload", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SnapshotResourceSummary {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.total_gpus != 0 {
            len += 1;
        }
        if self.total_vcpus != 0 {
            len += 1;
        }
        if self.total_memory_mb != 0 {
            len += 1;
        }
        if self.total_storage_mb != 0 {
            len += 1;
        }
        if self.active_leases != 0 {
            len += 1;
        }
        if !self.software_version.is_empty() {
            len += 1;
        }
        if !self.software_signature.is_empty() {
            len += 1;
        }
        if self.software_identity.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.SnapshotResourceSummary", len)?;
        if self.total_gpus != 0 {
            struct_ser.serialize_field("totalGpus", &self.total_gpus)?;
        }
        if self.total_vcpus != 0 {
            struct_ser.serialize_field("totalVcpus", &self.total_vcpus)?;
        }
        if self.total_memory_mb != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("totalMemoryMb", ToString::to_string(&self.total_memory_mb).as_str())?;
        }
        if self.total_storage_mb != 0 {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("totalStorageMb", ToString::to_string(&self.total_storage_mb).as_str())?;
        }
        if self.active_leases != 0 {
            struct_ser.serialize_field("activeLeases", &self.active_leases)?;
        }
        if !self.software_version.is_empty() {
            struct_ser.serialize_field("softwareVersion", &self.software_version)?;
        }
        if !self.software_signature.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("softwareSignature", pbjson::private::base64::encode(&self.software_signature).as_str())?;
        }
        if let Some(v) = self.software_identity.as_ref() {
            struct_ser.serialize_field("softwareIdentity", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SnapshotResourceSummary {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "total_gpus",
            "totalGpus",
            "total_vcpus",
            "totalVcpus",
            "total_memory_mb",
            "totalMemoryMb",
            "total_storage_mb",
            "totalStorageMb",
            "active_leases",
            "activeLeases",
            "software_version",
            "softwareVersion",
            "software_signature",
            "softwareSignature",
            "software_identity",
            "softwareIdentity",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            TotalGpus,
            TotalVcpus,
            TotalMemoryMb,
            TotalStorageMb,
            ActiveLeases,
            SoftwareVersion,
            SoftwareSignature,
            SoftwareIdentity,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "totalGpus" | "total_gpus" => Ok(GeneratedField::TotalGpus),
                            "totalVcpus" | "total_vcpus" => Ok(GeneratedField::TotalVcpus),
                            "totalMemoryMb" | "total_memory_mb" => Ok(GeneratedField::TotalMemoryMb),
                            "totalStorageMb" | "total_storage_mb" => Ok(GeneratedField::TotalStorageMb),
                            "activeLeases" | "active_leases" => Ok(GeneratedField::ActiveLeases),
                            "softwareVersion" | "software_version" => Ok(GeneratedField::SoftwareVersion),
                            "softwareSignature" | "software_signature" => Ok(GeneratedField::SoftwareSignature),
                            "softwareIdentity" | "software_identity" => Ok(GeneratedField::SoftwareIdentity),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SnapshotResourceSummary;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.SnapshotResourceSummary")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SnapshotResourceSummary, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut total_gpus__ = None;
                let mut total_vcpus__ = None;
                let mut total_memory_mb__ = None;
                let mut total_storage_mb__ = None;
                let mut active_leases__ = None;
                let mut software_version__ = None;
                let mut software_signature__ = None;
                let mut software_identity__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::TotalGpus => {
                            if total_gpus__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalGpus"));
                            }
                            total_gpus__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TotalVcpus => {
                            if total_vcpus__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalVcpus"));
                            }
                            total_vcpus__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TotalMemoryMb => {
                            if total_memory_mb__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalMemoryMb"));
                            }
                            total_memory_mb__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::TotalStorageMb => {
                            if total_storage_mb__.is_some() {
                                return Err(serde::de::Error::duplicate_field("totalStorageMb"));
                            }
                            total_storage_mb__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ActiveLeases => {
                            if active_leases__.is_some() {
                                return Err(serde::de::Error::duplicate_field("activeLeases"));
                            }
                            active_leases__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SoftwareVersion => {
                            if software_version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("softwareVersion"));
                            }
                            software_version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SoftwareSignature => {
                            if software_signature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("softwareSignature"));
                            }
                            software_signature__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SoftwareIdentity => {
                            if software_identity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("softwareIdentity"));
                            }
                            software_identity__ = map_.next_value()?;
                        }
                    }
                }
                Ok(SnapshotResourceSummary {
                    total_gpus: total_gpus__.unwrap_or_default(),
                    total_vcpus: total_vcpus__.unwrap_or_default(),
                    total_memory_mb: total_memory_mb__.unwrap_or_default(),
                    total_storage_mb: total_storage_mb__.unwrap_or_default(),
                    active_leases: active_leases__.unwrap_or_default(),
                    software_version: software_version__.unwrap_or_default(),
                    software_signature: software_signature__.unwrap_or_default(),
                    software_identity: software_identity__,
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.SnapshotResourceSummary", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for SoftwareIdentity {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.version.is_empty() {
            len += 1;
        }
        if !self.artifact_ref.is_empty() {
            len += 1;
        }
        if !self.digest_algorithm.is_empty() {
            len += 1;
        }
        if !self.digest.is_empty() {
            len += 1;
        }
        if !self.signature_type.is_empty() {
            len += 1;
        }
        if !self.signature.is_empty() {
            len += 1;
        }
        if !self.signature_ref.is_empty() {
            len += 1;
        }
        if !self.public_key_ref.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.SoftwareIdentity", len)?;
        if !self.version.is_empty() {
            struct_ser.serialize_field("version", &self.version)?;
        }
        if !self.artifact_ref.is_empty() {
            struct_ser.serialize_field("artifactRef", &self.artifact_ref)?;
        }
        if !self.digest_algorithm.is_empty() {
            struct_ser.serialize_field("digestAlgorithm", &self.digest_algorithm)?;
        }
        if !self.digest.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("digest", pbjson::private::base64::encode(&self.digest).as_str())?;
        }
        if !self.signature_type.is_empty() {
            struct_ser.serialize_field("signatureType", &self.signature_type)?;
        }
        if !self.signature.is_empty() {
            #[allow(clippy::needless_borrow)]
            #[allow(clippy::needless_borrows_for_generic_args)]
            struct_ser.serialize_field("signature", pbjson::private::base64::encode(&self.signature).as_str())?;
        }
        if !self.signature_ref.is_empty() {
            struct_ser.serialize_field("signatureRef", &self.signature_ref)?;
        }
        if !self.public_key_ref.is_empty() {
            struct_ser.serialize_field("publicKeyRef", &self.public_key_ref)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for SoftwareIdentity {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "version",
            "artifact_ref",
            "artifactRef",
            "digest_algorithm",
            "digestAlgorithm",
            "digest",
            "signature_type",
            "signatureType",
            "signature",
            "signature_ref",
            "signatureRef",
            "public_key_ref",
            "publicKeyRef",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Version,
            ArtifactRef,
            DigestAlgorithm,
            Digest,
            SignatureType,
            Signature,
            SignatureRef,
            PublicKeyRef,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "version" => Ok(GeneratedField::Version),
                            "artifactRef" | "artifact_ref" => Ok(GeneratedField::ArtifactRef),
                            "digestAlgorithm" | "digest_algorithm" => Ok(GeneratedField::DigestAlgorithm),
                            "digest" => Ok(GeneratedField::Digest),
                            "signatureType" | "signature_type" => Ok(GeneratedField::SignatureType),
                            "signature" => Ok(GeneratedField::Signature),
                            "signatureRef" | "signature_ref" => Ok(GeneratedField::SignatureRef),
                            "publicKeyRef" | "public_key_ref" => Ok(GeneratedField::PublicKeyRef),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = SoftwareIdentity;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.SoftwareIdentity")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<SoftwareIdentity, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut version__ = None;
                let mut artifact_ref__ = None;
                let mut digest_algorithm__ = None;
                let mut digest__ = None;
                let mut signature_type__ = None;
                let mut signature__ = None;
                let mut signature_ref__ = None;
                let mut public_key_ref__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Version => {
                            if version__.is_some() {
                                return Err(serde::de::Error::duplicate_field("version"));
                            }
                            version__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ArtifactRef => {
                            if artifact_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("artifactRef"));
                            }
                            artifact_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DigestAlgorithm => {
                            if digest_algorithm__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digestAlgorithm"));
                            }
                            digest_algorithm__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Digest => {
                            if digest__.is_some() {
                                return Err(serde::de::Error::duplicate_field("digest"));
                            }
                            digest__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SignatureType => {
                            if signature_type__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signatureType"));
                            }
                            signature_type__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Signature => {
                            if signature__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signature"));
                            }
                            signature__ = 
                                Some(map_.next_value::<::pbjson::private::BytesDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::SignatureRef => {
                            if signature_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("signatureRef"));
                            }
                            signature_ref__ = Some(map_.next_value()?);
                        }
                        GeneratedField::PublicKeyRef => {
                            if public_key_ref__.is_some() {
                                return Err(serde::de::Error::duplicate_field("publicKeyRef"));
                            }
                            public_key_ref__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(SoftwareIdentity {
                    version: version__.unwrap_or_default(),
                    artifact_ref: artifact_ref__.unwrap_or_default(),
                    digest_algorithm: digest_algorithm__.unwrap_or_default(),
                    digest: digest__.unwrap_or_default(),
                    signature_type: signature_type__.unwrap_or_default(),
                    signature: signature__.unwrap_or_default(),
                    signature_ref: signature_ref__.unwrap_or_default(),
                    public_key_ref: public_key_ref__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.SoftwareIdentity", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Storage {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.quantity.is_some() {
            len += 1;
        }
        if self.info.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.Storage", len)?;
        if let Some(v) = self.quantity.as_ref() {
            struct_ser.serialize_field("quantity", v)?;
        }
        if let Some(v) = self.info.as_ref() {
            struct_ser.serialize_field("info", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Storage {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "quantity",
            "info",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Quantity,
            Info,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "quantity" => Ok(GeneratedField::Quantity),
                            "info" => Ok(GeneratedField::Info),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Storage;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.Storage")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Storage, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut quantity__ = None;
                let mut info__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Quantity => {
                            if quantity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("quantity"));
                            }
                            quantity__ = map_.next_value()?;
                        }
                        GeneratedField::Info => {
                            if info__.is_some() {
                                return Err(serde::de::Error::duplicate_field("info"));
                            }
                            info__ = map_.next_value()?;
                        }
                    }
                }
                Ok(Storage {
                    quantity: quantity__,
                    info: info__,
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.Storage", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for StorageInfo {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.class.is_empty() {
            len += 1;
        }
        if !self.iops.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("akash.inventory.v1.StorageInfo", len)?;
        if !self.class.is_empty() {
            struct_ser.serialize_field("class", &self.class)?;
        }
        if !self.iops.is_empty() {
            struct_ser.serialize_field("iops", &self.iops)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for StorageInfo {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "class",
            "iops",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Class,
            Iops,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "class" => Ok(GeneratedField::Class),
                            "iops" => Ok(GeneratedField::Iops),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = StorageInfo;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct akash.inventory.v1.StorageInfo")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<StorageInfo, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut class__ = None;
                let mut iops__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Class => {
                            if class__.is_some() {
                                return Err(serde::de::Error::duplicate_field("class"));
                            }
                            class__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Iops => {
                            if iops__.is_some() {
                                return Err(serde::de::Error::duplicate_field("iops"));
                            }
                            iops__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(StorageInfo {
                    class: class__.unwrap_or_default(),
                    iops: iops__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("akash.inventory.v1.StorageInfo", FIELDS, GeneratedVisitor)
    }
}
