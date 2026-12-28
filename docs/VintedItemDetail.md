# VintedItemDetail

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **i64** |  | 
**title** | **String** |  | 
**price** | [**models::VintedPrice**](VintedPrice.md) |  | 
**brand_title** | Option<**String**> |  | [optional]
**display_title** | Option<**String**> |  | [optional]
**display_subtitle** | Option<**String**> |  | [optional]
**size_title** | Option<**String**> |  | [optional]
**status** | Option<**String**> |  | [optional]
**url** | **String** |  | 
**path** | Option<**String**> |  | [optional]
**is_visible** | Option<**bool**> |  | [optional][default to true]
**promoted** | Option<**bool**> |  | [optional][default to false]
**favourite_count** | Option<**i64**> |  | [optional][default to 0]
**view_count** | Option<**i64**> |  | [optional][default to 0]
**service_fee** | Option<**String**> |  | [optional]
**total_item_price** | Option<**String**> |  | [optional]
**content_source** | Option<**String**> |  | [optional]
**seller_country_code** | Option<**String**> | Physical country of the seller, ISO-2 upper-case. Populated only when a search requests seller-country enrichment via the seller_country filter. | [optional]
**similarity_score** | Option<**f64**> | Visual similarity to the query image, on Vinted's own scale, which has no fixed range and can change without notice. Use it only to rank items within the same response, never against a fixed threshold or across responses. Set only by search_by_image, and only when Vinted ranks the call; null otherwise, which says nothing about the item. | [optional]
**user** | Option<[**models::VintedUserSummary**](VintedUserSummary.md)> |  | [optional]
**photo** | Option<[**models::VintedPhoto**](VintedPhoto.md)> |  | [optional]
**photos** | Option<[**Vec<models::VintedPhoto>**](VintedPhoto.md)> |  | [optional]
**description** | Option<**String**> |  | [optional]
**catalog_id** | Option<**i64**> |  | [optional]
**color1** | Option<**String**> |  | [optional]
**color2** | Option<**String**> |  | [optional]
**package_size_id** | Option<**i64**> |  | [optional]
**is_favourite** | Option<**bool**> |  | [optional][default to false]
**can_buy** | Option<**bool**> |  | [optional][default to true]
**can_bundle** | Option<**bool**> |  | [optional][default to false]
**can_reserve** | Option<**bool**> |  | [optional][default to false]
**instant_buy** | Option<**bool**> |  | [optional][default to false]
**is_hidden** | Option<**bool**> |  | [optional][default to false]
**is_reserved** | Option<**bool**> |  | [optional][default to false]
**is_closed** | Option<**bool**> |  | [optional][default to false]
**seller** | Option<[**models::VintedSellerSummary**](VintedSellerSummary.md)> |  | [optional]
**size_id** | Option<**i64**> |  | [optional]
**status_id** | Option<**i64**> |  | [optional]
**brand_id** | Option<**i64**> |  | [optional]
**category** | Option<**Vec<String>**> |  | [optional]
**upload_date** | Option<**String**> | Vinted's own 'listed' wording, localised and relative ('9 uur geleden', 'Il y a 2 heures'). Some markets render it with no number at all ('godziny'), so it cannot be parsed into a date -- use uploaded_at. | [optional]
**uploaded_at** | Option<**String**> | Approximate absolute upload time, ISO 8601 UTC (e.g. '2026-09-23T11:28:44Z'), derived from the earliest photo Vinted timestamps, since the listing itself carries no creation time. It is approximate in both directions: replacing a photo after listing moves it later, and a photo uploaded before publishing can predate the listing by about 30 minutes. Null when Vinted stamps no photo. Item detail only -- search and image search responses carry no photo timestamps. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


