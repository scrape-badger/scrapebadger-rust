# GoogleResolveResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**results** | [**Vec<models::GoogleResolveRow>**](GoogleResolveRow.md) | One row for each result sent, in the order sent. | 
**retry_after_seconds** | Option<**i64**> | The smallest `retry_after_seconds` among the rows that are not ready. Null when every row is resolved or failed. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


