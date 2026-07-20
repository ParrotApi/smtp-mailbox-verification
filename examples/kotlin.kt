val client = OkHttpClient()

val request = Request.Builder()
    .url("https://email-mailbox-verification-api-smtp-handshake.p.rapidapi.com/verify?email=jane.doe%40gmail.com")
    .get()
    .addHeader("X-RapidAPI-Key", "YOUR_RAPIDAPI_KEY")
    .addHeader("X-RapidAPI-Host", "email-mailbox-verification-api-smtp-handshake.p.rapidapi.com")
    .build()

val response = client.newCall(request).execute()
println(response.body?.string())
