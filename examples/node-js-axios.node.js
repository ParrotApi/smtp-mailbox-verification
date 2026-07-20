import axios from 'axios';

const options = {
  method: 'GET',
  url: 'https://email-mailbox-verification-api-smtp-handshake.p.rapidapi.com/verify',
  params: {email: 'jane.doe@gmail.com'},
  headers: {
    'X-RapidAPI-Key': 'YOUR_RAPIDAPI_KEY',
    'X-RapidAPI-Host': 'email-mailbox-verification-api-smtp-handshake.p.rapidapi.com',
  },
};

const { data } = await axios.request(options);
console.log(data);
