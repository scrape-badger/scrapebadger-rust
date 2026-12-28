# VintedImageSearchRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**image_url** | Option<**String**> | Public HTTP(S) image URL. Supply exactly one of image_url or image_base64. | [optional]
**image_base64** | Option<**String**> | JPEG, PNG or WebP, at most 5 MiB decoded. Bare base64 or a data:image/...;base64 URL. | [optional]
**market** | Option<**String**> | Vinted market code; uk aliases gb | [optional][default to fr]
**page** | Option<**i64**> |  | [optional][default to 1]
**per_page** | Option<**i64**> |  | [optional][default to 20]
**price_from** | Option<**f64**> |  | [optional]
**price_to** | Option<**f64**> |  | [optional]
**brand_ids** | Option<**String**> | Comma-separated brand IDs | [optional]
**catalog_ids** | Option<**String**> | Comma-separated category IDs | [optional]
**color_ids** | Option<**String**> | Comma-separated color IDs | [optional]
**size_ids** | Option<**String**> | Comma-separated size IDs | [optional]
**material_ids** | Option<**String**> | Comma-separated material IDs | [optional]
**status_ids** | Option<**String**> | Comma-separated condition IDs | [optional]
**time** | Option<**i64**> | Pagination time from the preceding page | [optional]
**search_session_id** | Option<**String**> | Reuse across pages of one search | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


