# TODO List

this todo list covers new features to implement, they are sorted in order of implementation the first ones need to be implemented first

- [x] store all products in PocketBase (API-only) as well as in json, json is for easy reading from files for people, the API is for the app easy retrival.
- [x] add created_at and modified_at timestamps to products table
- [ ] create a list of products with brand, product name and size in ML, this list is going to be used to match products found on sites agains the known list of products by brand name and size
- [ ] implement a fuzzy match package to fuzzy match the products found agains the list of known products, the match assigns to each found product an id from the list of known produts so products with slightly different names from different sites are match to be closest name on the list of known products
- [ ] create a function to return a 2d structure (product to provider price) so rows are products (with brand name and size) and columns are the provider (the web site where the price comes from) and the cell value is the price
- [ ] once the 2d structure is created implement al simple algorithm to compare all prices from all providers for each product and compute a score, then sort the providers from cheapest to most expensive, the cheapest provider is going to be the best to buy from
- [x] for -match-products the time it takes for complete is time = products * provider_products * factor, need smart optimizations, for example length-bound optimization for bigram dice coefficient and other optimizations
- [ ] the -match-products only matches a single product_id for a pair of provider_id and provider_product.name this was by design by now products does not have size and for multiple provider_products as there are multiple sizes for the same product the table must allow for same product_id to match multiple provider_products with same provider_id name and size so basically change from contraint or index on provider_id name to provider_id name and size.
