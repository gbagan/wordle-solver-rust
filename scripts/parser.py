# parser for https://www.wordunscrambler.net/word-list/wordle-word-list

import requests
from bs4 import BeautifulSoup

url = "https://www.wordunscrambler.net/word-list/wordle-word-list"

headers = {
    "User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
                  "AppleWebKit/537.36 (KHTML, like Gecko) "
                  "Chrome/120.0 Safari/537.36"
}

response = requests.get(url, headers=headers)
response.raise_for_status()

html = response.text

# Parser le HTML
soup = BeautifulSoup(html, "html.parser")

# Extraire tous les mots dans les liens <a>
words = [a.text for li in soup.find_all("li", class_="invert light")
                    for a in li.find_all("a")]

for word in words:
    print(word)