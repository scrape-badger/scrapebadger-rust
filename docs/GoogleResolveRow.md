# GoogleResolveRow

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**link** | Option<**String**> | On a resolved row: the result's own URL. On any other row: the `link` that was sent, if any. | [optional]
**link_token** | Option<**String**> | Absent on a resolved row. On a row that is not ready: the token to send next time. It can differ from the one sent, so keep the latest. On a failed row: the token that was sent. | [optional]
**retry_after_seconds** | Option<**i64**> | Set on a row that is not ready: how many seconds to wait before sending its `link_token` again. At least 1. | [optional]
**error** | Option<**String**> | Set on a failed row: why the link will not resolve. Do not send this `link_token` again. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


