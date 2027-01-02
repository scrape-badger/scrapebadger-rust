# KayakHotel

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**hotel_id** | **i64** |  | 
**name** | **String** |  | 
**property_type** | Option<**String**> |  | 
**stars** | Option<**f64**> |  | 
**rating** | Option<[**models::KayakRating**](KayakRating.md)> |  | 
**price_per_night** | Option<**f64**> | Price of a night, before taxes. | 
**total_price** | Option<**f64**> | Price of the whole stay, with taxes and fees. | 
**highest_price_per_night** | Option<**f64**> | The highest price Kayak has seen for this hotel, null when it has none. | 
**savings_percent** | Option<**f64**> | How far Kayak says the price is below the usual one, null when it is not. | 
**currency** | **String** | The currency of every price, as ISO 4217. | 
**latitude** | Option<**f64**> |  | 
**longitude** | Option<**f64**> |  | 
**city** | Option<**String**> |  | 
**neighborhood** | Option<**String**> |  | 
**distance** | Option<**String**> | Distance as the site writes it. | 
**brand** | Option<**String**> |  | 
**phone** | Option<**String**> |  | 
**website_url** | Option<**String**> |  | 
**description** | Option<**String**> |  | 
**amenities** | [**Vec<models::KayakNamedCode>**](KayakNamedCode.md) |  | 
**images** | **Vec<String>** |  | 
**offers_count** | **i64** | How many offers there are in all. | 
**offers** | [**Vec<models::KayakHotelOffer>**](KayakHotelOffer.md) | Where to book it, cheapest first, as many as `max_offers`. | 
**url** | **String** | The same page on Kayak. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


