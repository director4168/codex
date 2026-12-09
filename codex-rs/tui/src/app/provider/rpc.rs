// Modification notice (2026-12-08): director_Carter <director4168@163.com>; Chinese TUI distribution, localization and/or attribution updates. See NOTICE and MODIFICATIONS.md. Original notices are retained.
//! Provider catalog and config writes used by the settings panel and sign-in wizard.

use codex_app_server_client::AppServerRequestHandle;
use codex_app_server_client::TypedRequestError;
use codex_app_server_protocol::ClientRequest;
use codex_app_server_protocol::ConfigWriteResponse;
use codex_app_server_protocol::ModelProviderConfigWriteParams;
use codex_app_server_protocol::ModelProviderConfigWriteResponse;
use codex_app_server_protocol::ModelProviderDefaultSetParams;
use codex_app_server_protocol::ModelProviderListParams;
use codex_app_server_protocol::ModelProviderListResponse;
use codex_app_server_protocol::ModelProviderSummary;
use codex_app_server_protocol::ProviderSettingsPatch;
use codex_app_server_protocol::RequestId;
use uuid::Uuid;

pub(crate) const UNCONFIRMED_CREATE: &str = "无法确认是否保存成功。再次添加前请检查提供商列表。";

pub(crate) enum ProviderWrite {
    Saved(ModelProviderSummary),
    UnconfirmedCreate,
}

pub(crate) async fn list_providers(
    handle: &AppServerRequestHandle,
) -> Result<ModelProviderListResponse, String> {
    handle
        .request_typed(ClientRequest::ModelProviderList {
            request_id: RequestId::String(Uuid::new_v4().to_string()),
            params: ModelProviderListParams {},
        })
        .await
        .map_err(request_error)
}

pub(crate) async fn write_provider(
    handle: &AppServerRequestHandle,
    params: ModelProviderConfigWriteParams,
) -> Result<ProviderWrite, String> {
    let create = matches!(&params.settings, ProviderSettingsPatch::CustomGateway(gateway) if gateway.provider_id.is_none());
    match handle
        .request_typed::<ModelProviderConfigWriteResponse>(
            ClientRequest::ModelProviderConfigWrite {
                request_id: RequestId::String(Uuid::new_v4().to_string()),
                params,
            },
        )
        .await
    {
        Ok(response) => Ok(ProviderWrite::Saved(response.provider)),
        // A lost reply or a failed read-back can follow a committed write.
        Err(err)
            if create
                && match &err {
                    TypedRequestError::Server { source, .. } => source.code == -32603,
                    TypedRequestError::Transport { .. } | TypedRequestError::Deserialize { .. } => {
                        true
                    }
                } =>
        {
            Ok(ProviderWrite::UnconfirmedCreate)
        }
        Err(TypedRequestError::Server { source, .. }) => Err(source.message),
        Err(err) => Err(err.to_string()),
    }
}

pub(crate) async fn set_default_provider(
    handle: &AppServerRequestHandle,
    id: &str,
) -> Result<ConfigWriteResponse, TypedRequestError> {
    handle
        .request_typed(ClientRequest::ModelProviderDefaultSet {
            request_id: RequestId::String(Uuid::new_v4().to_string()),
            params: ModelProviderDefaultSetParams {
                provider_id: id.into(),
            },
        })
        .await
}

pub(crate) fn override_reason(response: ConfigWriteResponse) -> String {
    response
        .overridden_metadata
        .map(|metadata| metadata.message)
        .unwrap_or_else(|| "更高优先级的设置覆盖了此选择。".into())
}

pub(super) fn request_error(err: TypedRequestError) -> String {
    if unsupported_method(&err) {
        return "请更新已连接的应用服务以浏览模型提供商。".into();
    }
    format!("无法加载模型提供商：{err}")
}

pub(super) fn unsupported_method(err: &TypedRequestError) -> bool {
    matches!(err, TypedRequestError::Server { method, source }
        if source.code == -32601
            || (source.code == -32600
                && source
                    .message
                    .starts_with(&format!("Invalid request: unknown variant `{method}`"))))
}
