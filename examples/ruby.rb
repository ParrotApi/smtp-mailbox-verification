require 'uri'
require 'net/http'

url = URI("https://email-mailbox-verification-api-smtp-handshake.p.rapidapi.com/verify?email=jane.doe%40gmail.com")
http = Net::HTTP.new(url.host, url.port)
http.use_ssl = true

request = Net::HTTP::Get.new(url)
request["X-RapidAPI-Key"] = 'YOUR_RAPIDAPI_KEY'
request["X-RapidAPI-Host"] = 'email-mailbox-verification-api-smtp-handshake.p.rapidapi.com'

response = http.request(request)
puts response.read_body
