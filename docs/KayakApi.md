# \KayakApi

All URIs are relative to *https://scrapebadger.com*

Method | HTTP request | Description
------------- | ------------- | -------------
[**kayak_explore_destinations**](KayakApi.md#kayak_explore_destinations) | **GET** /v1/kayak/flights/explore | Explore destinations
[**kayak_find_places**](KayakApi.md#kayak_find_places) | **GET** /v1/kayak/places | Find places
[**kayak_get_car_price_calendar**](KayakApi.md#kayak_get_car_price_calendar) | **GET** /v1/kayak/cars/calendar | Get car price calendar
[**kayak_get_flight_price_calendar**](KayakApi.md#kayak_get_flight_price_calendar) | **GET** /v1/kayak/flights/calendar | Get flight price calendar
[**kayak_get_hotel**](KayakApi.md#kayak_get_hotel) | **GET** /v1/kayak/hotels/{hotel_id} | Get hotel
[**kayak_get_hotel_calendar**](KayakApi.md#kayak_get_hotel_calendar) | **GET** /v1/kayak/hotels/calendar | Get hotel calendar
[**kayak_get_hotel_rates**](KayakApi.md#kayak_get_hotel_rates) | **GET** /v1/kayak/hotels/{hotel_id}/rates | Get hotel rates
[**kayak_get_hotel_reviews**](KayakApi.md#kayak_get_hotel_reviews) | **GET** /v1/kayak/hotels/{hotel_id}/reviews | Get hotel reviews
[**kayak_kayak_scraper_health_check**](KayakApi.md#kayak_kayak_scraper_health_check) | **GET** /v1/kayak/health | Kayak scraper health check
[**kayak_kayak_scraper_health_check_head**](KayakApi.md#kayak_kayak_scraper_health_check_head) | **HEAD** /v1/kayak/health | Kayak scraper health check
[**kayak_list_markets**](KayakApi.md#kayak_list_markets) | **GET** /v1/kayak/markets | List markets
[**kayak_search_flights**](KayakApi.md#kayak_search_flights) | **GET** /v1/kayak/flights/search | Search flights
[**kayak_search_hotels**](KayakApi.md#kayak_search_hotels) | **GET** /v1/kayak/hotels/search | Search hotels
[**kayak_search_rental_cars**](KayakApi.md#kayak_search_rental_cars) | **GET** /v1/kayak/cars/search | Search rental cars



## kayak_explore_destinations

> models::KayakExplore kayak_explore_destinations(origin, departure_date, return_date, min_days, max_days, max_price, nonstop, limit, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Explore destinations

Everywhere one can fly from an airport and the lowest price Kayak knows for each place, cheapest first, with its dates, airline and stops. 5 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**origin** | **String** | Airport or city code to leave from. | [required] |
**departure_date** | Option<**String**> | First day of the period to travel in; with `return_date`. As YYYY-MM-DD, at most a year ahead. |  |
**return_date** | Option<**String**> | Last day of the period; with `departure_date`. As YYYY-MM-DD, at most a year ahead. |  |
**min_days** | Option<**i64**> | Shortest trip, in days. |  |
**max_days** | Option<**i64**> | Longest trip, in days. |  |
**max_price** | Option<**i64**> | Highest price, in the market's currency. |  |
**nonstop** | Option<**bool**> | Only nonstop flights. |  |[default to false]
**limit** | Option<**i64**> | Destinations in the answer. |  |[default to 100]
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakExplore**](KayakExplore.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_find_places

> models::KayakPlaces kayak_find_places(query, r#type, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Find places

The airports, cities, regions, landmarks and hotels that match a text, with their codes: `airport_code` for flights, `place_id` for hotels and cars. 2 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**query** | **String** | A place's name or an airport code. | [required] |
**r#type** | Option<**String**> | Only airports, or only cities. |  |[default to any]
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakPlaces**](KayakPlaces.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_get_car_price_calendar

> models::KayakCalendar kayak_get_car_price_calendar(location, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Get car price calendar

What a rental car costs on each day of the coming year in a place, with a low, medium or high mark. 5 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**location** | **String** | An airport code, a `place_id` of `/v1/kayak/places` (airport or city), or a name. | [required] |
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakCalendar**](KayakCalendar.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_get_flight_price_calendar

> models::KayakCalendar kayak_get_flight_price_calendar(origin, destination, trip_type, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Get flight price calendar

What a route costs on each day of the coming year, as Kayak shows it in its date picker, with a low, medium or high mark. Use it to find the cheap days before a search. 5 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**origin** | **String** | Airport or city code to leave from. | [required] |
**destination** | **String** | Airport or city code to fly to. | [required] |
**trip_type** | Option<**String**> | Prices of a round trip or of one way. |  |[default to round_trip]
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakCalendar**](KayakCalendar.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_get_hotel

> models::KayakHotelDetails kayak_get_hotel(hotel_id, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Get hotel

One hotel: address, coordinates, stars, phone, check-in times, policies, all amenities, photos, and the landmarks, transport and airports around it. 5 credits.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**hotel_id** | **i64** | The hotel's id, `hotel_id` of a hotel search, such as 25341. | [required] |
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakHotelDetails**](KayakHotelDetails.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_get_hotel_calendar

> models::KayakHotelCalendar kayak_get_hotel_calendar(destination, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Get hotel calendar

Which days of the coming year are low, medium or high for hotels in a city, as Kayak rates them. Levels only, no prices, and only for the days Kayak has rated: usually 100 to 340 of them, depending on the city and the market. 5 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**destination** | **String** | A city: a `place_id` of `/v1/kayak/places` such as `city:28501`, or a name such as `London`, for which the first match is taken. Kayak has no such calendar for a region, an airport or a landmark. | [required] |
**market** | Option<**String**> | The country site to ask, as a two-letter code: each has a calendar of its own. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakHotelCalendar**](KayakHotelCalendar.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_get_hotel_rates

> models::KayakHotelRates kayak_get_hotel_rates(hotel_id, check_in, check_out, adults, rooms, children_ages, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Get hotel rates

Every rate Kayak has for one hotel and one stay, by provider and room, cheapest first. `sign_in_required` marks prices that Kayak shows to its members only. 5 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**hotel_id** | **i64** | The hotel's id, `hotel_id` of a hotel search, such as 25341. | [required] |
**check_in** | **String** | First night. As YYYY-MM-DD, at most a year ahead. | [required] |
**check_out** | **String** | Day of departure. As YYYY-MM-DD, at most a year ahead. | [required] |
**adults** | Option<**i64**> | Adults in all rooms. |  |[default to 2]
**rooms** | Option<**i64**> | Rooms. |  |[default to 1]
**children_ages** | Option<**String**> | Ages of the children, separated by commas, such as `4,9`. |  |
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakHotelRates**](KayakHotelRates.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_get_hotel_reviews

> models::KayakHotelReviews kayak_get_hotel_reviews(hotel_id, traveler_type, min_score, max_score, months, query, page, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Get hotel reviews

Guest reviews of a hotel from several sites, 10 a page, with the text, score and source. The first page also has what the reviews say together: pros, cons, topics and who travels there. 5 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**hotel_id** | **i64** | The hotel's id, `hotel_id` of a hotel search, such as 25341. | [required] |
**traveler_type** | Option<**String**> | Only reviews by these travelers. |  |
**min_score** | Option<**i64**> | Lowest score out of 10. |  |[default to 0]
**max_score** | Option<**i64**> | Highest score out of 10. |  |[default to 10]
**months** | Option<**String**> | Only stays in these months, as numbers separated by commas: `6,7,8`. |  |
**query** | Option<**String**> | Only reviews with this text. |  |
**page** | Option<**i64**> | The page, from 1. |  |[default to 1]
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakHotelReviews**](KayakHotelReviews.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_kayak_scraper_health_check

> serde_json::Value kayak_kayak_scraper_health_check()
Kayak scraper health check

Check health of the Kayak scraper service (accepts HEAD).

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_kayak_scraper_health_check_head

> serde_json::Value kayak_kayak_scraper_health_check_head()
Kayak scraper health check

Check health of the Kayak scraper service (accepts HEAD).

### Parameters

This endpoint does not need any parameter.

### Return type

[**serde_json::Value**](serde_json::Value.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_list_markets

> models::KayakMarkets kayak_list_markets(prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
List markets

The 59 country sites of Kayak that the `market` parameter takes, with their currency and language. 1 credit.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakMarkets**](KayakMarkets.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_search_flights

> models::KayakFlightSearch kayak_search_flights(origin, destination, departure_date, return_date, legs, flexible_dates, nearby_origin_airports, nearby_destination_airports, cabin_class, adults, children_ages, infants_on_lap, sort, stops, airlines, exclude_airlines, alliance, providers, min_price, max_price, max_duration_minutes, carry_on_included, checked_bag_included, page, limit, max_offers, max_wait, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Search flights

Flights for one way, a round trip or up to six legs, with every offer Kayak found: airline and agency prices, bags, change and cancellation terms, and the link to book. The answer also has the price trend, the cheapest, quickest and best price, and the filter values of the whole search. 10 credits; empty results free.  Give `origin`, `destination` and `departure_date` (and `return_date`), or `legs` for a multi-city trip. Airport and city codes both work: `/v1/kayak/places` finds them.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**origin** | Option<**String**> | Airport or city code to leave from, such as JFK or NYC. Required without `legs`. |  |
**destination** | Option<**String**> | Airport or city code to fly to. Required without `legs`. |  |
**departure_date** | Option<**String**> | Day of the first flight. Required without `legs`. As YYYY-MM-DD, at most a year ahead. |  |
**return_date** | Option<**String**> | Day of the flight back; leave it out for one way. As YYYY-MM-DD, at most a year ahead. |  |
**legs** | Option<**String**> | A multi-city trip of 2 to 6 flights instead of the four parameters above: `NYC-LON:2027-03-10,LON-PAR:2027-03-15`. |  |
**flexible_dates** | Option<**String**> | Also search the days around. |  |[default to exact]
**nearby_origin_airports** | Option<**bool**> | Also search airports near the origin. |  |[default to false]
**nearby_destination_airports** | Option<**bool**> | Also search airports near the destination. |  |[default to false]
**cabin_class** | Option<**String**> | Cabin. |  |[default to economy]
**adults** | Option<**i64**> | Travelers of 18 or older. At most 9 travelers in all. |  |[default to 1]
**children_ages** | Option<**String**> | Ages (0 to 17) of the children with a seat of their own, separated by commas, such as `4,9`. |  |
**infants_on_lap** | Option<**i64**> | Infants under 2 without a seat, at most one for each adult. |  |[default to 0]
**sort** | Option<**String**> | Order of the results. |  |[default to best]
**stops** | Option<**String**> | Most stops in each direction. |  |[default to any]
**airlines** | Option<**String**> | Only these airlines, as IATA codes separated by commas: `BA,AA`. |  |
**exclude_airlines** | Option<**String**> | Not these airlines: `FR,U2`. Not together with `airlines`. |  |
**alliance** | Option<**String**> | Only airlines of this alliance. |  |
**providers** | Option<**String**> | Only offers of these providers: ids from `filters.providers`, separated by commas. |  |
**min_price** | Option<**i64**> | Lowest price, in the market's currency. |  |
**max_price** | Option<**i64**> | Highest price, in the market's currency. |  |
**max_duration_minutes** | Option<**i64**> | Longest flight time of a direction, in minutes. |  |
**carry_on_included** | Option<**bool**> | Only fares with a carry-on bag. |  |[default to false]
**checked_bag_included** | Option<**bool**> | Only fares with a checked bag. |  |[default to false]
**page** | Option<**i64**> | The page, from 1. |  |[default to 1]
**limit** | Option<**i64**> | Results on a page. |  |[default to 20]
**max_offers** | Option<**i64**> | How many offers to list for each result. |  |[default to 5]
**max_wait** | Option<**i64**> | Seconds to wait for Kayak to finish the search. A search nobody made lately takes 15 to 45 s. When the time runs out the answer holds what was found until then, with `complete: false`. |  |[default to 30]
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakFlightSearch**](KayakFlightSearch.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_search_hotels

> models::KayakHotelSearch kayak_search_hotels(destination, check_in, check_out, adults, rooms, children_ages, sort, min_stars, min_rating, min_price, max_price, free_cancellation, free_breakfast, free_parking, pay_later, amenities, property_types, neighborhoods, providers, page, max_offers, max_wait, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Search hotels

Hotels, apartments and hostels in a city, region or country, or near an airport or landmark, for a stay: prices at every provider, guest score, photos, amenities and the filter values of the whole search. About 25 hotels a page. 10 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**destination** | **String** | Where: a `place_id` of `/v1/kayak/places` such as `city:28501`, an airport code, or a name such as `London`, for which the first match is taken. | [required] |
**check_in** | **String** | First night. As YYYY-MM-DD, at most a year ahead. | [required] |
**check_out** | **String** | Day of departure. As YYYY-MM-DD, at most a year ahead. | [required] |
**adults** | Option<**i64**> | Adults in all rooms. |  |[default to 2]
**rooms** | Option<**i64**> | Rooms. |  |[default to 1]
**children_ages** | Option<**String**> | Ages of the children, separated by commas, such as `4,9`. |  |
**sort** | Option<**String**> | Order of the results. |  |[default to recommended]
**min_stars** | Option<**i64**> | Fewest stars. |  |
**min_rating** | Option<**i64**> | Lowest guest score out of 10. |  |
**min_price** | Option<**i64**> | Lowest price, in the market's currency. |  |
**max_price** | Option<**i64**> | Highest price, in the market's currency. |  |
**free_cancellation** | Option<**bool**> | Only offers with free cancellation. |  |[default to false]
**free_breakfast** | Option<**bool**> | Only offers with breakfast. |  |[default to false]
**free_parking** | Option<**bool**> | Only hotels with free parking. |  |[default to false]
**pay_later** | Option<**bool**> | Only offers paid at the hotel. |  |[default to false]
**amenities** | Option<**String**> | Only hotels with these amenities: ids from `filters.amenities`, separated by commas, such as `wifi,pool`. |  |
**property_types** | Option<**String**> | Only these types: ids from `filters.property_types`, such as `hotel,hostel`. |  |
**neighborhoods** | Option<**String**> | Only these neighborhoods: ids from `filters.neighborhoods`. |  |
**providers** | Option<**String**> | Only offers of these providers: ids from `filters.providers`. |  |
**page** | Option<**i64**> | The page, from 1. |  |[default to 1]
**max_offers** | Option<**i64**> | How many offers to list for each result. |  |[default to 5]
**max_wait** | Option<**i64**> | Seconds to wait for Kayak to finish the search. A search nobody made lately takes 15 to 45 s. When the time runs out the answer holds what was found until then, with `complete: false`. |  |[default to 30]
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakHotelSearch**](KayakHotelSearch.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## kayak_search_rental_cars

> models::KayakCarSearch kayak_search_rental_cars(pick_up_location, pick_up_date, drop_off_date, drop_off_location, pick_up_time, drop_off_time, driver_age, sort, car_classes, agencies, transmission, fuel_types, payment_types, providers, free_cancellation, min_price, max_price, page, limit, max_offers, max_wait, market, prefer, x_callback_url, idempotency_key, r#async, async_wait, callback_url, idempotency_key2)
Search rental cars

Rental cars at an airport or in a city, with the price at every provider, the rental company, seats, bags, transmission, fuel policy, mileage and deposit, and the filter values of the whole search. 10 credits; empty results free.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**pick_up_location** | **String** | Where to pick the car up: an airport code such as LAX, a `place_id` of `/v1/kayak/places` (airport or city), or a name. | [required] |
**pick_up_date** | **String** | Day of the pick-up. As YYYY-MM-DD, at most a year ahead. | [required] |
**drop_off_date** | **String** | Day of the return. As YYYY-MM-DD, at most a year ahead. | [required] |
**drop_off_location** | Option<**String**> | Where to return it, when elsewhere. |  |
**pick_up_time** | Option<**String**> | Local time, on the hour or half hour. |  |[default to 12:00]
**drop_off_time** | Option<**String**> | Local time, on the hour or half hour. |  |[default to 12:00]
**driver_age** | Option<**i64**> | The driver's age: young and old drivers pay more. |  |
**sort** | Option<**String**> | Order of the results. |  |[default to recommended]
**car_classes** | Option<**String**> | Only these classes: ids from `filters.classes`, separated by commas, such as `small,suv`. |  |
**agencies** | Option<**String**> | Only these rental companies: ids from `filters.agencies`, such as `avis,hertz`. |  |
**transmission** | Option<**String**> | Only this transmission. |  |
**fuel_types** | Option<**String**> | Only these: ids from `filters.fuel_types`, such as `Hybrid,Electric`. |  |
**payment_types** | Option<**String**> | Only these: ids from `filters.payment_types`, such as `POSTPAY`. |  |
**providers** | Option<**String**> | Only offers of these providers: ids from `filters.providers`. |  |
**free_cancellation** | Option<**bool**> | Only offers with free cancellation. |  |[default to false]
**min_price** | Option<**i64**> | Lowest price, in the market's currency. |  |
**max_price** | Option<**i64**> | Highest price, in the market's currency. |  |
**page** | Option<**i64**> | The page, from 1. |  |[default to 1]
**limit** | Option<**i64**> | Results on a page. |  |[default to 15]
**max_offers** | Option<**i64**> | How many offers to list for each result. |  |[default to 5]
**max_wait** | Option<**i64**> | Seconds to wait for Kayak to finish the search. A search nobody made lately takes 15 to 45 s. When the time runs out the answer holds what was found until then, with `complete: false`. |  |[default to 30]
**market** | Option<**String**> | The country site to ask, as a two-letter code: it sets the currency and the language. All of them: `/v1/kayak/markets`. |  |[default to us]
**prefer** | Option<**String**> | `respond-async[, wait=N]` (RFC 7240): run the call async. If it has not finished after `wait` seconds (0-120, default 25) the answer is `202` with a `request_id`; poll `GET /v1/requests/{request_id}`. Its `wait=` wins over `async_wait`; without one, `async_wait` sets the wait. |  |
**x_callback_url** | Option<**String**> | An `https` URL that receives the signed `request.completed` webhook when the call finishes. Implies async: on its own (no `Prefer`, `async` or `async_wait`) the answer is an immediate `202`; with `Prefer: respond-async` or `async=true` the call still waits 25 s unless a wait is given. Wins over `callback_url`. |  |
**idempotency_key** | Option<**String**> | 1-200 visible ASCII characters, per account, kept as long as the result (about 15 minutes). The same key on the same call returns that call's current state (`Idempotent-Replayed: true`) without running or billing it again; on a different call it is `409 idempotency_key_reused`. Applies to async calls only; on a synchronous call it is ignored. Wins over `idempotency_key`. |  |
**r#async** | Option<**bool**> | Query form of `Prefer: respond-async`: `true` or `1` (also `yes`, `on`; `false`, `0`, `no`, `off` leave the call synchronous). Waits 25 s unless `async_wait` is given. Not sent to the scraper. |  |
**async_wait** | Option<**i64**> | Seconds (0-120; values outside are clamped) to wait for the result before answering `202`. Implies async. Not sent to the scraper. |  |
**callback_url** | Option<**String**> | Query form of `X-Callback-URL` (URL-encode it). Implies async; on its own the answer is an immediate `202` (wait 0). Not sent to the scraper. |  |
**idempotency_key2** | Option<**String**> | Query form of `Idempotency-Key`. Not sent to the scraper. |  |

### Return type

[**models::KayakCarSearch**](KayakCarSearch.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

