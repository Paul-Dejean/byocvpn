use std::{
    env::current_exe,
    iter::once,
    mem::zeroed,
    net::IpAddr,
    os::windows::ffi::OsStrExt,
    ptr::{from_mut, null, null_mut},
};

use byocvpn_core::error::{Result, TunnelError};
use tracing::info;
use windows_sys::{
    Win32::{
        Foundation::HANDLE,
        NetworkManagement::WindowsFilteringPlatform::{
            FWP_ACTION_BLOCK, FWP_ACTION_PERMIT, FWP_BYTE_ARRAY16, FWP_BYTE_ARRAY16_TYPE,
            FWP_BYTE_BLOB, FWP_BYTE_BLOB_TYPE, FWP_CONDITION_FLAG_IS_LOOPBACK,
            FWP_CONDITION_VALUE0, FWP_CONDITION_VALUE0_0, FWP_MATCH_EQUAL, FWP_MATCH_FLAGS_ALL_SET,
            FWP_UINT8, FWP_UINT16, FWP_UINT32, FWP_VALUE0, FWP_VALUE0_0, FWPM_CONDITION_ALE_APP_ID,
            FWPM_CONDITION_FLAGS, FWPM_CONDITION_IP_LOCAL_ADDRESS, FWPM_CONDITION_IP_LOCAL_PORT,
            FWPM_CONDITION_IP_PROTOCOL, FWPM_CONDITION_IP_REMOTE_ADDRESS,
            FWPM_CONDITION_IP_REMOTE_PORT, FWPM_FILTER_CONDITION0, FWPM_FILTER0,
            FWPM_LAYER_ALE_AUTH_CONNECT_V4, FWPM_LAYER_ALE_AUTH_CONNECT_V6,
            FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V4, FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V6, FWPM_SESSION0,
            FWPM_SUBLAYER0, FwpmEngineClose0, FwpmEngineOpen0, FwpmFilterAdd0,
            FwpmFilterDeleteByKey0, FwpmFreeMemory0, FwpmGetAppIdFromFileName0, FwpmSubLayerAdd0,
            FwpmSubLayerDeleteByKey0, FwpmTransactionAbort0, FwpmTransactionBegin0,
            FwpmTransactionCommit0,
        },
        System::Rpc::RPC_C_AUTHN_WINNT,
    },
    core::GUID,
};

use super::{
    Firewall, TunnelPassage,
    windows::{
        FilterAction, FilterCondition, FilterDirection, FilterFamily, FilterSpecification,
        build_filter_specifications,
    },
};

const SUBLAYER_NAME: &str = "ByocVPN kill switch";
const SUBLAYER_WEIGHT: u16 = u16::MAX;
const SUBLAYER_KEY: GUID = GUID {
    data1: 0x6279_6f63,
    data2: 0x6279,
    data3: 0x6f63,
    data4: *b"vpn-kill",
};
const FILTER_KEY_DATA2: u16 = 0x6279;
const FILTER_KEY_DATA3: u16 = 0x6f63;
const FILTER_KEY_DATA4: [u8; 8] = *b"vpn-filt";
const RESERVED_FILTER_KEY_COUNT: u32 = 128;
const WFP_SUCCESS: u32 = 0;
const FILTER_NOT_FOUND: u32 = 0x8032_0003;
const SUBLAYER_NOT_FOUND: u32 = 0x8032_0007;
const ALREADY_EXISTS: u32 = 0x8032_0009;

type AddressStorage = Vec<Box<FWP_BYTE_ARRAY16>>;

#[derive(Debug, Default, Clone, Copy)]
pub struct WfpFirewall;

struct FilterEngine {
    handle: HANDLE,
}

unsafe impl Send for FilterEngine {}

impl Drop for FilterEngine {
    fn drop(&mut self) {
        let _close_code = unsafe { FwpmEngineClose0(self.handle) };
    }
}

struct ApplicationIdentifier {
    blob: *mut FWP_BYTE_BLOB,
}

impl Drop for ApplicationIdentifier {
    fn drop(&mut self) {
        let mut memory = self.blob.cast();
        unsafe { FwpmFreeMemory0(&raw mut memory) };
    }
}

impl Firewall for WfpFirewall {
    fn apply_closed_rules(&self, passage: Option<&TunnelPassage>) -> Result<()> {
        apply_closed_rules(passage)
    }

    fn remove_rules(&self) -> Result<()> {
        remove_rules()
    }
}

fn apply_closed_rules(passage: Option<&TunnelPassage>) -> Result<()> {
    let specifications = build_filter_specifications(passage);
    let engine = open_filter_engine()?;
    run_filter_transaction(&engine, |engine| {
        delete_filters(engine)?;
        add_sublayer(engine)?;
        add_filters(engine, &specifications)
    })?;

    info!(has_tunnel = passage.is_some(), "kill switch applied");
    Ok(())
}

fn remove_rules() -> Result<()> {
    let engine = open_filter_engine()?;
    run_filter_transaction(&engine, |engine| {
        delete_filters(engine)?;
        delete_sublayer(engine)
    })?;

    info!("kill switch removed");
    Ok(())
}

fn open_filter_engine() -> Result<FilterEngine> {
    let session: FWPM_SESSION0 = unsafe { zeroed() };
    let mut handle: HANDLE = null_mut();
    let code = unsafe {
        FwpmEngineOpen0(
            null(),
            RPC_C_AUTHN_WINNT,
            null(),
            &raw const session,
            &raw mut handle,
        )
    };
    check_filter_code("open the filter engine", code)?;
    Ok(FilterEngine { handle })
}

fn run_filter_transaction(
    engine: &FilterEngine,
    change_filters: impl FnOnce(&FilterEngine) -> Result<()>,
) -> Result<()> {
    let begin_code = unsafe { FwpmTransactionBegin0(engine.handle, 0) };
    check_filter_code("begin the filter transaction", begin_code)?;

    if let Err(error) = change_filters(engine) {
        let _abort_code = unsafe { FwpmTransactionAbort0(engine.handle) };
        return Err(error);
    }

    let commit_code = unsafe { FwpmTransactionCommit0(engine.handle) };
    check_filter_code("commit the filter transaction", commit_code)
}

fn delete_filters(engine: &FilterEngine) -> Result<()> {
    for filter_index in 0..RESERVED_FILTER_KEY_COUNT {
        let filter_key = build_filter_key(filter_index);
        let code = unsafe { FwpmFilterDeleteByKey0(engine.handle, &raw const filter_key) };
        if code != FILTER_NOT_FOUND {
            check_filter_code("delete a filter", code)?;
        }
    }
    Ok(())
}

fn delete_sublayer(engine: &FilterEngine) -> Result<()> {
    let sublayer_key = SUBLAYER_KEY;
    let code = unsafe { FwpmSubLayerDeleteByKey0(engine.handle, &raw const sublayer_key) };
    if code == SUBLAYER_NOT_FOUND {
        return Ok(());
    }
    check_filter_code("delete the filter sublayer", code)
}

fn add_sublayer(engine: &FilterEngine) -> Result<()> {
    let mut sublayer_name = encode_wide(SUBLAYER_NAME);
    let mut sublayer: FWPM_SUBLAYER0 = unsafe { zeroed() };
    sublayer.subLayerKey = SUBLAYER_KEY;
    sublayer.displayData.name = sublayer_name.as_mut_ptr();
    sublayer.weight = SUBLAYER_WEIGHT;

    let code = unsafe { FwpmSubLayerAdd0(engine.handle, &raw const sublayer, null_mut()) };
    if code == ALREADY_EXISTS {
        return Ok(());
    }
    check_filter_code("add the filter sublayer", code)
}

fn add_filters(engine: &FilterEngine, specifications: &[FilterSpecification]) -> Result<()> {
    let specification_count = u32::try_from(specifications.len()).unwrap_or(u32::MAX);
    if specification_count > RESERVED_FILTER_KEY_COUNT {
        return Err(TunnelError::KillSwitchFilter {
            operation: "fit the filters in the reserved keys",
            code: specification_count,
        }
        .into());
    }

    let application_identifier = read_daemon_application_identifier()?;
    for (filter_index, specification) in (0..RESERVED_FILTER_KEY_COUNT).zip(specifications) {
        add_filter(
            engine,
            build_filter_key(filter_index),
            specification,
            &application_identifier,
        )?;
    }
    Ok(())
}

const fn build_filter_key(filter_index: u32) -> GUID {
    GUID {
        data1: filter_index,
        data2: FILTER_KEY_DATA2,
        data3: FILTER_KEY_DATA3,
        data4: FILTER_KEY_DATA4,
    }
}

fn read_daemon_application_identifier() -> Result<ApplicationIdentifier> {
    let executable = current_exe().map_err(TunnelError::io("locate the daemon executable"))?;
    let executable_path: Vec<u16> = executable
        .as_os_str()
        .encode_wide()
        .chain(once(0))
        .collect();

    let mut blob: *mut FWP_BYTE_BLOB = null_mut();
    let code = unsafe { FwpmGetAppIdFromFileName0(executable_path.as_ptr(), &raw mut blob) };
    check_filter_code("read the daemon application identifier", code)?;
    Ok(ApplicationIdentifier { blob })
}

fn add_filter(
    engine: &FilterEngine,
    filter_key: GUID,
    specification: &FilterSpecification,
    application_identifier: &ApplicationIdentifier,
) -> Result<()> {
    let mut address_storage = AddressStorage::new();
    let mut conditions: Vec<FWPM_FILTER_CONDITION0> = specification
        .conditions
        .iter()
        .map(|condition| {
            build_filter_condition(*condition, application_identifier, &mut address_storage)
        })
        .collect();
    let mut filter_name = encode_wide(specification.name);

    let mut filter: FWPM_FILTER0 = unsafe { zeroed() };
    filter.displayData.name = filter_name.as_mut_ptr();
    filter.layerKey = select_layer_key(specification.family, specification.direction);
    filter.filterKey = filter_key;
    filter.subLayerKey = SUBLAYER_KEY;
    filter.weight = FWP_VALUE0 {
        r#type: FWP_UINT8,
        Anonymous: FWP_VALUE0_0 {
            uint8: specification.weight(),
        },
    };
    filter.numFilterConditions = u32::try_from(conditions.len()).unwrap_or(u32::MAX);
    filter.filterCondition = if conditions.is_empty() {
        null_mut()
    } else {
        conditions.as_mut_ptr()
    };
    filter.action.r#type = match specification.action {
        FilterAction::Permit => FWP_ACTION_PERMIT,
        FilterAction::Block => FWP_ACTION_BLOCK,
    };

    let code = unsafe { FwpmFilterAdd0(engine.handle, &raw const filter, null_mut(), null_mut()) };
    check_filter_code("add a filter", code)
}

fn build_filter_condition(
    condition: FilterCondition,
    application_identifier: &ApplicationIdentifier,
    address_storage: &mut AddressStorage,
) -> FWPM_FILTER_CONDITION0 {
    match condition {
        FilterCondition::Loopback => FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_FLAGS,
            matchType: FWP_MATCH_FLAGS_ALL_SET,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_UINT32,
                Anonymous: FWP_CONDITION_VALUE0_0 {
                    uint32: FWP_CONDITION_FLAG_IS_LOOPBACK,
                },
            },
        },
        FilterCondition::DaemonApplication => FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_ALE_APP_ID,
            matchType: FWP_MATCH_EQUAL,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_BYTE_BLOB_TYPE,
                Anonymous: FWP_CONDITION_VALUE0_0 {
                    byteBlob: application_identifier.blob,
                },
            },
        },
        FilterCondition::LocalAddress(address) => {
            build_address_condition(FWPM_CONDITION_IP_LOCAL_ADDRESS, address, address_storage)
        }
        FilterCondition::RemoteAddress(address) => {
            build_address_condition(FWPM_CONDITION_IP_REMOTE_ADDRESS, address, address_storage)
        }
        FilterCondition::Protocol(protocol) => FWPM_FILTER_CONDITION0 {
            fieldKey: FWPM_CONDITION_IP_PROTOCOL,
            matchType: FWP_MATCH_EQUAL,
            conditionValue: FWP_CONDITION_VALUE0 {
                r#type: FWP_UINT8,
                Anonymous: FWP_CONDITION_VALUE0_0 { uint8: protocol },
            },
        },
        FilterCondition::LocalPort(port) => {
            build_port_condition(FWPM_CONDITION_IP_LOCAL_PORT, port)
        }
        FilterCondition::RemotePort(port) => {
            build_port_condition(FWPM_CONDITION_IP_REMOTE_PORT, port)
        }
    }
}

fn build_address_condition(
    field_key: GUID,
    address: IpAddr,
    address_storage: &mut AddressStorage,
) -> FWPM_FILTER_CONDITION0 {
    let condition_value = match address {
        IpAddr::V4(ipv4_address) => FWP_CONDITION_VALUE0 {
            r#type: FWP_UINT32,
            Anonymous: FWP_CONDITION_VALUE0_0 {
                uint32: u32::from(ipv4_address),
            },
        },
        IpAddr::V6(ipv6_address) => {
            let mut stored_address = Box::new(FWP_BYTE_ARRAY16 {
                byteArray16: ipv6_address.octets(),
            });
            let address_pointer = from_mut(stored_address.as_mut());
            address_storage.push(stored_address);
            FWP_CONDITION_VALUE0 {
                r#type: FWP_BYTE_ARRAY16_TYPE,
                Anonymous: FWP_CONDITION_VALUE0_0 {
                    byteArray16: address_pointer,
                },
            }
        }
    };
    FWPM_FILTER_CONDITION0 {
        fieldKey: field_key,
        matchType: FWP_MATCH_EQUAL,
        conditionValue: condition_value,
    }
}

const fn build_port_condition(field_key: GUID, port: u16) -> FWPM_FILTER_CONDITION0 {
    FWPM_FILTER_CONDITION0 {
        fieldKey: field_key,
        matchType: FWP_MATCH_EQUAL,
        conditionValue: FWP_CONDITION_VALUE0 {
            r#type: FWP_UINT16,
            Anonymous: FWP_CONDITION_VALUE0_0 { uint16: port },
        },
    }
}

const fn select_layer_key(family: FilterFamily, direction: FilterDirection) -> GUID {
    match (family, direction) {
        (FilterFamily::V4, FilterDirection::Outbound) => FWPM_LAYER_ALE_AUTH_CONNECT_V4,
        (FilterFamily::V6, FilterDirection::Outbound) => FWPM_LAYER_ALE_AUTH_CONNECT_V6,
        (FilterFamily::V4, FilterDirection::Inbound) => FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V4,
        (FilterFamily::V6, FilterDirection::Inbound) => FWPM_LAYER_ALE_AUTH_RECV_ACCEPT_V6,
    }
}

fn check_filter_code(operation: &'static str, code: u32) -> Result<()> {
    if code == WFP_SUCCESS {
        return Ok(());
    }
    Err(TunnelError::KillSwitchFilter { operation, code }.into())
}

fn encode_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(once(0)).collect()
}
