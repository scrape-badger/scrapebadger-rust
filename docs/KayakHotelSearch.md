# KayakHotelSearch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**market** | **String** | The country site asked. | 
**currency** | **String** | The currency of every price, as ISO 4217. | 
**destination** | [**models::KayakPlaceRef**](KayakPlaceRef.md) |  | 
**check_in** | **String** |  | 
**check_out** | **String** |  | 
**nights** | **i64** | Nights of the stay. | 
**complete** | **bool** |  | 
**total_results** | **i64** | Results of the search before filters. | 
**filtered_results** | **i64** | Results left by the filters. | 
**page** | **i64** | The page, from 1. | 
**hotels** | [**Vec<models::KayakHotel>**](KayakHotel.md) |  | 
**filters** | [**models::KayakHotelFilters**](KayakHotelFilters.md) | The values each filter can take in this search, with how many results have them and the lowest price. | 
**url** | **String** | The same page on Kayak. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


