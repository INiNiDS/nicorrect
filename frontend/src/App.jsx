import {useState} from 'react'

function App() {
    const [text, setText] = useState("")
    const [error, setError] = useState(null)

    return (
        <div className="bg-[#212120] min-h-screen flex flex-col items-center justify-center p-8">
            <h1 className="text-4xl font-bold text-4xl font-bold text-white">Nicorrect</h1>
            <div
                className="p-6 rounded-xl flex flex-col gap-4 max-w-md w-full"
                style={{background: 'var(--hc-ink)', color: 'var(--hc-cream)'}}
            >
                <hc-input label="Write text to fix" name="text" placeholder="hww Are yu?" value={text} onInput={(e) => setText(e.target.value)}></hc-input>
                <hc-button onClick={async () => {
                    try {
                        setError(null)
                        const text_for_backend = {
                            text: text
                        }
                        const fixed = await fetch("https://nicorrect.ininids.hackclub.app/fix", { // I really don't want to change exe on server
                            method: 'POST',
                            headers: {
                                'Content-Type': 'application/json'
                            },
                            body: JSON.stringify(text_for_backend)
                        })

                        if (!fixed.ok) {
                            throw new Error(`There is a problem with backend: ${fixed.status}`)
                        }
                        const json = await fixed.json()
                        setText(json.text)
                    }
                    catch (e) {
                        setError(e.message)
                    }
                }}>Fix</hc-button>
                {error && (
                    <hc-callout tone="danger" heading="Error">{error}</hc-callout>
                )}
            </div>
        </div>
    )
}

export default App