module rr4 (
    input  logic clk, rst,
    input  logic [3:0] request,
    input  logic accept,
    output logic [3:0] grant
);
    logic [1:0] start, winner;
    logic found;
    integer i;
    logic [1:0] index;
    // A combinational offer; request may change between rounds.
    always @* begin
        grant = 0;
        winner = start;
        found = 0;
        for (i = 0; i < 4; i = i + 1) begin
            index = start + i[1:0];
            if (!found && request[index]) begin
                grant[index] = 1;
                winner = index;
                found = 1;
            end
        end
    end
    always @(posedge clk) begin
        if (rst) start <= 0;
        else if (accept && found) start <= winner + 2'd1;
    end
endmodule
