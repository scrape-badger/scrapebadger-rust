# WebhookEvent

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**event** | **String** |  | 
**request_id** | **String** |  | 
**batch_id** | Option<**String**> | Set for an item of `POST /v1/batch`. | 
**status** | **i64** | The call's own HTTP status. | 
**headers** | **std::collections::HashMap<String, String>** | The call's kept response headers, lower-case (content-type, x-credits-used, x-request-duration-ms). | 
**result_url** | **String** |  | 
**result_expires_at** | **i64** | Unix time. | 
**body_size** | **i64** |  | 
**body** | Option<[**serde_json::Value**](.md)> | The call's body: parsed JSON for a JSON response, else text; null when omitted. | 
**body_omitted** | Option<**bool**> | Present (true) when the body was over 1 MB: fetch `result_url`. | [optional]
**attempt** | **i64** |  | 
**sent_at** | **i64** | Unix time of this attempt. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


