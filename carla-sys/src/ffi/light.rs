//! Lights: `FfiLightManager` (client/light_manager.hpp), `FfiLightList`
//! (client/light_list.hpp) and `FfiLightRef` (client/light.hpp).
//!
//! cxx can't put the shared enum `FfiRpcLightGroup` in a `CxxVector`, so the
//! per-light group lists (`SetLightGroupList2`, `GetLightGroupList`) carry its
//! `u8` values (`FfiRpcLightGroup { repr }`); the active flags of
//! `SetActiveList` / `IsActiveList` are `u8` 0/1 as cxx can't hold `std::vector<bool>`.

#[cxx::bridge(namespace = "carla_rust::client")]
mod ffi {
    unsafe extern "C++" {
        include!("carla_rust/cxx_bridge.hpp");

        type FfiError = crate::ffi::types::FfiError;
        type FfiLightManager = crate::ffi::types::FfiLightManager;
        type FfiLightList = crate::ffi::types::FfiLightList;
        type FfiLightRef = crate::ffi::types::FfiLightRef;
        type FfiClientLightState = crate::ffi::types::FfiClientLightState;
        #[namespace = "carla_rust::sensor::data"]
        type FfiColor = crate::ffi::types::FfiColor;
        #[namespace = "carla_rust::rpc"]
        type FfiRpcLightGroup = crate::ffi::types::FfiRpcLightGroup;
        #[namespace = "carla_rust::geom"]
        type FfiLocation = crate::ffi::types::FfiLocation;

        // FfiLightManager: many lights at once
        fn GetAllLights(
            self: &FfiLightManager,
            type_: FfiRpcLightGroup,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLightList>;
        fn GetTurnedOnLights(
            self: &FfiLightManager,
            type_: FfiRpcLightGroup,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLightList>;
        fn GetTurnedOffLights(
            self: &FfiLightManager,
            type_: FfiRpcLightGroup,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<FfiLightList>;
        fn TurnOnList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            error: Pin<&mut FfiError>,
        );
        fn TurnOffList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            error: Pin<&mut FfiError>,
        );
        fn SetActiveList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            active: &CxxVector<u8>,
            error: Pin<&mut FfiError>,
        );
        fn IsActiveList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<u8>>;
        fn SetColorList1(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            color: FfiColor,
            error: Pin<&mut FfiError>,
        );
        fn SetColorList2(
            self: Pin<&mut FfiLightManager>,
            lights: Pin<&mut FfiLightList>,
            colors: &CxxVector<FfiColor>,
            error: Pin<&mut FfiError>,
        );
        fn GetColorList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<FfiColor>>;
        fn SetIntensityList1(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            intensity: f32,
            error: Pin<&mut FfiError>,
        );
        fn SetIntensityList2(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            intensities: Pin<&mut CxxVector<f32>>,
            error: Pin<&mut FfiError>,
        );
        fn GetIntensityList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<f32>>;
        fn SetLightGroupList1(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            group: FfiRpcLightGroup,
            error: Pin<&mut FfiError>,
        );
        fn SetLightGroupList2(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            groups: &CxxVector<u8>,
            error: Pin<&mut FfiError>,
        );
        fn GetLightGroupList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<u8>>;
        fn SetLightStateList1(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            state: FfiClientLightState,
            error: Pin<&mut FfiError>,
        );
        fn SetLightStateList2(
            self: Pin<&mut FfiLightManager>,
            lights: Pin<&mut FfiLightList>,
            states: Pin<&mut CxxVector<FfiClientLightState>>,
            error: Pin<&mut FfiError>,
        );
        fn GetLightStateList(
            self: &FfiLightManager,
            lights: Pin<&mut FfiLightList>,
            error: Pin<&mut FfiError>,
        ) -> UniquePtr<CxxVector<FfiClientLightState>>;

        // FfiLightManager: one light by id
        fn GetColor(self: &FfiLightManager, id: u32, error: Pin<&mut FfiError>) -> FfiColor;
        fn GetIntensity(self: &FfiLightManager, id: u32, error: Pin<&mut FfiError>) -> f32;
        fn GetLightState(
            self: &FfiLightManager,
            id: u32,
            error: Pin<&mut FfiError>,
        ) -> FfiClientLightState;
        fn GetLightGroup(
            self: &FfiLightManager,
            id: u32,
            error: Pin<&mut FfiError>,
        ) -> FfiRpcLightGroup;
        fn IsActive(self: &FfiLightManager, id: u32, error: Pin<&mut FfiError>) -> bool;
        fn SetActive(self: &FfiLightManager, id: u32, active: bool, error: Pin<&mut FfiError>);
        fn SetColor(self: &FfiLightManager, id: u32, color: FfiColor, error: Pin<&mut FfiError>);
        fn SetIntensity(self: &FfiLightManager, id: u32, intensity: f32, error: Pin<&mut FfiError>);
        fn SetLightState(
            self: &FfiLightManager,
            id: u32,
            new_state: &FfiClientLightState,
            error: Pin<&mut FfiError>,
        );
        fn SetLightGroup(
            self: &FfiLightManager,
            id: u32,
            group: FfiRpcLightGroup,
            error: Pin<&mut FfiError>,
        );

        // FfiLightList
        fn size(self: &FfiLightList) -> usize;
        /// The returned reference points into the list: it must not outlive it.
        fn at(self: Pin<&mut FfiLightList>, index: usize) -> UniquePtr<FfiLightRef>;

        // FfiLightRef
        fn GetColor(self: &FfiLightRef, error: Pin<&mut FfiError>) -> FfiColor;
        fn GetId(self: &FfiLightRef) -> u32;
        fn GetIntensity(self: &FfiLightRef, error: Pin<&mut FfiError>) -> f32;
        fn GetLocation(self: &FfiLightRef, error: Pin<&mut FfiError>) -> FfiLocation;
        fn GetLightGroup(self: &FfiLightRef, error: Pin<&mut FfiError>) -> FfiRpcLightGroup;
        fn GetLightState(self: &FfiLightRef, error: Pin<&mut FfiError>) -> FfiClientLightState;
        fn IsOn(self: &FfiLightRef, error: Pin<&mut FfiError>) -> bool;
        fn IsOff(self: &FfiLightRef, error: Pin<&mut FfiError>) -> bool;
        fn SetColor(self: Pin<&mut FfiLightRef>, color: FfiColor, error: Pin<&mut FfiError>);
        fn SetIntensity(self: Pin<&mut FfiLightRef>, intensity: f32, error: Pin<&mut FfiError>);
        fn SetLightGroup(
            self: Pin<&mut FfiLightRef>,
            group: FfiRpcLightGroup,
            error: Pin<&mut FfiError>,
        );
        fn SetLightState(
            self: Pin<&mut FfiLightRef>,
            state: &FfiClientLightState,
            error: Pin<&mut FfiError>,
        );
        fn TurnOn(self: Pin<&mut FfiLightRef>, error: Pin<&mut FfiError>);
        fn TurnOff(self: Pin<&mut FfiLightRef>, error: Pin<&mut FfiError>);
    }
}
