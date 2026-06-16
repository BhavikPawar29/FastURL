async function shortenUrl() {

    const url = document.getElementById("urlInput").value;

    const alias = document.getElementById("aliasInput").value;
    
    const response = await fetch("/shorten", {
        method: "POST",
        headers: {
            "Content-Type": "application/json"
        },

        body: JSON.stringify({
            url: url,
            alias: alias === "" ? null : alias
        })
    });

    const data = await response.json();

    if (!response.ok) {

    document.getElementById("result").innerHTML = `
        <p style="color:#ef4444">
            ${data.error}
        </p>
    `;

    return;
}

    document.getElementById("result").innerHTML =
    `
    <p>${data.short_url}</p>

    <button onclick="copyUrl('${data.short_url}')">
        Copy
    </button>
    `;
}

function copyUrl(url){

    navigator.clipboard.writeText(url);

    const toast = document.getElementById("toast");

    toast.style.display = "block";

    setTimeout(() => {

        toast.style.display = "none";

    }, 2000);

}