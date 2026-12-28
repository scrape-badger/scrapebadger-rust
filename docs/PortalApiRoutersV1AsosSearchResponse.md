# PortalApiRoutersV1AsosSearchResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**market** | **String** |  | 
**search_term** | Option<**String**> |  | [optional]
**category_name** | Option<**String**> |  | [optional]
**total_results** | **i64** |  | 
**offset** | **i64** |  | 
**limit** | **i64** |  | 
**next_offset** | Option<**i64**> |  | [optional]
**products** | [**Vec<models::Product>**](Product.md) |  | 
**facets** | Option<[**Vec<std::collections::HashMap<String, serde_json::Value>>**](std::collections::HashMap.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


