# Product

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **i64** |  | 
**name** | **String** |  | 
**product_code** | Option<[**serde_json::Value**](.md)> |  | [optional]
**brand_name** | Option<**String**> |  | [optional]
**brand_id** | Option<**i64**> |  | [optional]
**colour** | Option<**String**> |  | [optional]
**colour_way_id** | Option<**i64**> |  | [optional]
**price** | Option<[**models::Price**](Price.md)> |  | [optional]
**url** | Option<**String**> |  | [optional]
**image_url** | Option<**String**> |  | [optional]
**additional_image_urls** | Option<**Vec<String>**> |  | [optional]
**images** | Option<[**Vec<std::collections::HashMap<String, serde_json::Value>>**](std::collections::HashMap.md)> |  | [optional]
**variants** | Option<[**Vec<models::Variant>**](Variant.md)> |  | [optional]
**is_selling_fast** | Option<**bool**> |  | [optional]
**is_restocking_soon** | Option<**bool**> |  | [optional]
**is_in_stock** | Option<**bool**> |  | [optional]
**gender** | Option<**String**> |  | [optional]
**description** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**ratings** | Option<[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)> |  | [optional]
**breadcrumbs** | Option<[**Vec<std::collections::HashMap<String, serde_json::Value>>**](std::collections::HashMap.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


