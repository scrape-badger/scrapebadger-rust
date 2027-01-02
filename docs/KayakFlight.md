# KayakFlight

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**price** | **f64** | Price of the best offer, counted as `price_basis` of the search says. | 
**total_price** | Option<**f64**> | Price for all travelers. | 
**currency** | **String** | The currency of every price, as ISO 4217. | 
**is_best** | **bool** |  | 
**is_cheapest** | **bool** |  | 
**duration_minutes** | **i64** |  | 
**self_transfer** | **bool** | Connecting flights are on separate bookings, so baggage has to be checked in again. | 
**legs** | [**Vec<models::KayakFlightLeg>**](KayakFlightLeg.md) | The directions of the trip, in order. | 
**offers_count** | **i64** | How many offers there are in all. | 
**offers** | [**Vec<models::KayakFlightOffer>**](KayakFlightOffer.md) | Where to book it, cheapest first, as many as `max_offers`. | 
**url** | **String** | The same page on Kayak. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


