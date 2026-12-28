# AsyncCallbackStatus

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**request_id** | **String** |  | 
**state** | **String** | `pending`: the call is still running. `delivering`: an attempt is under way or the next retry is due at `next_attempt_at`. `delivered`: the endpoint answered 2xx. `failed`: every attempt failed, a final status (not 408/429/5xx) came back, or a gateway restart interrupted the delivery (`last_error` \"interrupted (gateway restart)\"). | 
**attempts** | **i64** |  | 
**last_status** | Option<**i64**> | HTTP status of the last attempt. | [optional]
**last_error** | Option<**String**> | Short error class of the last attempt, e.g. `HTTP 503`, `timeout`. | [optional]
**next_attempt_at** | Option<**i64**> | Unix time of the next retry. | [optional]
**delivered_at** | Option<**i64**> | Unix time. | [optional]
**callback_host** | **String** | Host of the callback URL only (never its path or query). | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


