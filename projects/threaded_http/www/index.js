document.addEventListener('click', function(event) {
    const h1 = event.target.closest('h1');
    if (h1) {
        alert(`Hello! You clicked me for something? I am ${h1.textContent}`);
    }
});