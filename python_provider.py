from openrouter import OpenRouter
import os

_api_key = ""
    
def ask_ai(prompt, history, screen, methods):
    global _api_key
    with OpenRouter(
        api_key= _api_key,
    ) as open_router:
        res = open_router.chat.send(
            messages=[
                {"content": f"This is your prompt {prompt}, this is the history {history}, this is the current screen {screen}. These are the methods exposed to you {methods}", "role": "user"},
            ],
            model="particle-ai/particle-1:free",
            stream=False,
        )
        return res