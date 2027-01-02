# KayakFlightSearch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**market** | **String** | The country site asked. | 
**currency** | **String** | The currency of every price, as ISO 4217. | 
**trip_type** | **String** |  | 
**legs** | [**Vec<models::KayakSearchedLeg>**](KayakSearchedLeg.md) | The directions of the trip, in order. | 
**passengers** | [**models::KayakPassengers**](KayakPassengers.md) | The travelers Kayak searched for. | 
**price_basis** | **String** | What `price` counts: `per_person`, or `total` for all travelers, which Kayak uses when a lap infant travels. | 
**price_trend** | Option<**String**> | Kayak's advice: buy, wait or undecided; null without one. | 
**complete** | **bool** | False when Kayak was still adding flights at the time limit (`max_wait`). | 
**total_results** | **i64** | Results of the search before filters. | 
**filtered_results** | **i64** | Results left by the filters. | 
**page** | **i64** | The page, from 1. | 
**limit** | **i64** |  | 
**price_summary** | [**models::KayakPriceSummary**](KayakPriceSummary.md) |  | 
**flights** | [**Vec<models::KayakFlight>**](KayakFlight.md) |  | 
**filters** | [**models::KayakFlightFilters**](KayakFlightFilters.md) | The values each filter can take in this search, with how many results have them and the lowest price. | 
**url** | **String** | The same page on Kayak. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


